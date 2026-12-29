//! The Windows queries the dev environment needs about other programs:
//! who listens on a port, who has a file open, which services run in a
//! process, a process's executable, and whether this process is elevated.
//! Written for haskone against the Win32 API directly, so the engine does
//! not depend on the task manager's collection code.

use std::path::{Path, PathBuf};

use windows::Win32::Foundation::{CloseHandle, ERROR_INSUFFICIENT_BUFFER, ERROR_MORE_DATA, HANDLE};
use windows::Win32::NetworkManagement::IpHelper::{
    GetExtendedTcpTable, GetExtendedUdpTable, MIB_TCP6ROW_OWNER_PID, MIB_TCPROW_OWNER_PID,
    MIB_UDP6ROW_OWNER_PID, MIB_UDPROW_OWNER_PID, TCP_TABLE_OWNER_PID_LISTENER, UDP_TABLE_OWNER_PID,
};
use windows::Win32::Security::{GetTokenInformation, TOKEN_ELEVATION, TOKEN_QUERY, TokenElevation};
use windows::Win32::System::RestartManager::{
    CCH_RM_SESSION_KEY, RM_PROCESS_INFO, RmEndSession, RmGetList, RmRegisterResources,
    RmStartSession,
};
use windows::Win32::System::Services::{
    CloseServiceHandle, ENUM_SERVICE_STATUS_PROCESSW, EnumServicesStatusExW, OpenSCManagerW,
    SC_ENUM_PROCESS_INFO, SC_MANAGER_CONNECT, SC_MANAGER_ENUMERATE_SERVICE, SERVICE_ACTIVE,
    SERVICE_WIN32,
};
use windows::Win32::System::Threading::{
    GetCurrentProcess, OpenProcess, OpenProcessToken, PROCESS_NAME_WIN32,
    PROCESS_QUERY_LIMITED_INFORMATION, QueryFullProcessImageNameW,
};
use windows::core::{PCWSTR, PWSTR};

use crate::Protocol;

const AF_INET: u32 = 2;
const AF_INET6: u32 = 23;

/// Closes a kernel handle when dropped.
struct Owned(HANDLE);

impl Drop for Owned {
    fn drop(&mut self) {
        let _ = unsafe { CloseHandle(self.0) };
    }
}

/// The full Win32 path of a process's executable, when this user may ask.
pub fn image_path(pid: u32) -> Option<PathBuf> {
    let process =
        Owned(unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) }.ok()?);
    // Long paths can exceed MAX_PATH; 32 767 characters is the NT limit.
    let mut name = vec![0u16; 32_768];
    let mut length = name.len() as u32;
    unsafe {
        QueryFullProcessImageNameW(
            process.0,
            PROCESS_NAME_WIN32,
            PWSTR(name.as_mut_ptr()),
            &mut length,
        )
    }
    .ok()?;
    name.truncate(length as usize);
    Some(PathBuf::from(String::from_utf16_lossy(&name)))
}

/// Fills a table from one of the IP Helper "extended table" calls, growing
/// the buffer while the table grows between the size query and the read.
fn ip_table(read: impl Fn(Option<*mut core::ffi::c_void>, &mut u32) -> u32) -> Option<Vec<u64>> {
    let mut bytes = 0u32;
    for _ in 0..4 {
        // u64 storage keeps the rows aligned however the table lays them out.
        let mut buffer = vec![0u64; (bytes as usize).div_ceil(8).max(1)];
        let mut size = (buffer.len() * 8) as u32;
        match read(Some(buffer.as_mut_ptr().cast()), &mut size) {
            0 => return Some(buffer),
            code if code == ERROR_INSUFFICIENT_BUFFER.0 => bytes = size + 1024,
            _ => return None,
        }
    }
    None
}

/// The rows of a table read by [`ip_table`]: a u32 count, then the rows.
fn rows<Row: Copy>(table: &[u64]) -> Vec<Row> {
    let base = table.as_ptr().cast::<u8>();
    let count = unsafe { base.cast::<u32>().read() } as usize;
    // Rows start after the count, at the row type's own alignment.
    let start = size_of::<u32>().next_multiple_of(align_of::<Row>());
    let room = (table.len() * 8).saturating_sub(start) / size_of::<Row>();
    (0..count.min(room))
        .map(|i| unsafe {
            base.add(start + i * size_of::<Row>())
                .cast::<Row>()
                .read_unaligned()
        })
        .collect()
}

/// A port as the IP Helper tables store it: network byte order in the low
/// 16 bits.
fn port_of(stored: u32) -> u16 {
    u16::from_be(stored as u16)
}

/// The processes listening on `port` (TCP) or bound to it (UDP), over IPv4
/// and IPv6, each once.
pub fn port_owners(protocol: Protocol, port: u16) -> Vec<u32> {
    let mut pids = Vec::new();
    match protocol {
        Protocol::Tcp => {
            let table = |family: u32| {
                ip_table(|buffer, size| unsafe {
                    GetExtendedTcpTable(
                        buffer,
                        size,
                        false,
                        family,
                        TCP_TABLE_OWNER_PID_LISTENER,
                        0,
                    )
                })
            };
            if let Some(t) = table(AF_INET) {
                pids.extend(
                    rows::<MIB_TCPROW_OWNER_PID>(&t)
                        .iter()
                        .filter(|r| port_of(r.dwLocalPort) == port)
                        .map(|r| r.dwOwningPid),
                );
            }
            if let Some(t) = table(AF_INET6) {
                pids.extend(
                    rows::<MIB_TCP6ROW_OWNER_PID>(&t)
                        .iter()
                        .filter(|r| port_of(r.dwLocalPort) == port)
                        .map(|r| r.dwOwningPid),
                );
            }
        }
        Protocol::Udp => {
            let table = |family: u32| {
                ip_table(|buffer, size| unsafe {
                    GetExtendedUdpTable(buffer, size, false, family, UDP_TABLE_OWNER_PID, 0)
                })
            };
            if let Some(t) = table(AF_INET) {
                pids.extend(
                    rows::<MIB_UDPROW_OWNER_PID>(&t)
                        .iter()
                        .filter(|r| port_of(r.dwLocalPort) == port)
                        .map(|r| r.dwOwningPid),
                );
            }
            if let Some(t) = table(AF_INET6) {
                pids.extend(
                    rows::<MIB_UDP6ROW_OWNER_PID>(&t)
                        .iter()
                        .filter(|r| port_of(r.dwLocalPort) == port)
                        .map(|r| r.dwOwningPid),
                );
            }
        }
    }
    pids.sort_unstable();
    pids.dedup();
    pids
}

/// A running service: its short name and the process it runs in.
pub struct Service {
    pub name: String,
    pub pid: u32,
}

/// Reads a NUL-terminated wide string the service manager handed back.
fn wide_string(text: PWSTR) -> String {
    if text.is_null() {
        return String::new();
    }
    unsafe { text.to_string() }.unwrap_or_default()
}

/// The running Win32 services with their process IDs; empty when the
/// service manager cannot be asked.
pub fn running_services() -> Vec<Service> {
    let Ok(manager) = (unsafe {
        OpenSCManagerW(
            PCWSTR::null(),
            PCWSTR::null(),
            SC_MANAGER_CONNECT | SC_MANAGER_ENUMERATE_SERVICE,
        )
    }) else {
        return Vec::new();
    };
    let mut services = Vec::new();
    let mut resume = 0u32;
    // u64 storage: the entries hold pointers into the same buffer.
    let mut buffer = vec![0u64; 64 * 1024 / 8];
    loop {
        let mut needed = 0u32;
        let mut returned = 0u32;
        let bytes = unsafe {
            std::slice::from_raw_parts_mut(buffer.as_mut_ptr().cast::<u8>(), buffer.len() * 8)
        };
        let result = unsafe {
            EnumServicesStatusExW(
                manager,
                SC_ENUM_PROCESS_INFO,
                SERVICE_WIN32,
                SERVICE_ACTIVE,
                Some(bytes),
                &mut needed,
                &mut returned,
                Some(&mut resume),
                PCWSTR::null(),
            )
        };
        let more = match &result {
            Ok(()) => false,
            Err(e) if e.code() == ERROR_MORE_DATA.to_hresult() => true,
            Err(_) => break,
        };
        let entries = unsafe {
            std::slice::from_raw_parts(
                buffer.as_ptr().cast::<ENUM_SERVICE_STATUS_PROCESSW>(),
                returned as usize,
            )
        };
        services.extend(entries.iter().map(|entry| Service {
            name: wide_string(entry.lpServiceName),
            pid: entry.ServiceStatusProcess.dwProcessId,
        }));
        if !more {
            break;
        }
        if returned == 0 {
            // Not even one entry fitted: grow to what the manager asked for.
            buffer = vec![0u64; (needed as usize).div_ceil(8) + 1];
        }
    }
    let _ = unsafe { CloseServiceHandle(manager) };
    services
}

/// A process the Restart Manager says has a file open.
pub struct Locker {
    pub pid: u32,
    /// The name the Restart Manager gives it, for a process this user
    /// cannot open to read its executable.
    pub app_name: String,
    pub service: Option<String>,
}

fn until_nul(text: &[u16]) -> String {
    let end = text.iter().position(|&c| c == 0).unwrap_or(text.len());
    String::from_utf16_lossy(&text[..end])
}

/// The processes with `path` open, through a Restart Manager session.
/// Errors name the step and the Win32 code only.
pub fn file_lockers(path: &Path) -> Result<Vec<Locker>, String> {
    let mut session = 0u32;
    let mut key = [0u16; CCH_RM_SESSION_KEY as usize + 1];
    let started = unsafe { RmStartSession(&mut session, None, PWSTR(key.as_mut_ptr())) };
    if started.0 != 0 {
        return Err(format!("starting a session failed ({})", started.0));
    }
    let found = lockers_in(session, path);
    // Ending can only fail for a session that is already gone.
    let _ = unsafe { RmEndSession(session) };
    found
}

fn lockers_in(session: u32, path: &Path) -> Result<Vec<Locker>, String> {
    let wide: Vec<u16> = path
        .as_os_str()
        .to_string_lossy()
        .encode_utf16()
        .chain(Some(0))
        .collect();
    let files = [PCWSTR(wide.as_ptr())];
    let registered = unsafe { RmRegisterResources(session, Some(&files), None, None) };
    if registered.0 != 0 {
        return Err(format!("registering the file failed ({})", registered.0));
    }
    let mut room = 8u32;
    for _ in 0..4 {
        let mut needed = 0u32;
        let mut count = room;
        let mut reasons = 0u32;
        let mut list = vec![RM_PROCESS_INFO::default(); room as usize];
        let status = unsafe {
            RmGetList(
                session,
                &mut needed,
                &mut count,
                Some(list.as_mut_ptr()),
                &mut reasons,
            )
        };
        if status == ERROR_MORE_DATA {
            room = needed + 4;
            continue;
        }
        if status.0 != 0 {
            return Err(format!("listing the processes failed ({})", status.0));
        }
        list.truncate(count as usize);
        return Ok(list
            .iter()
            .map(|info| {
                let service = until_nul(&info.strServiceShortName);
                Locker {
                    pid: info.Process.dwProcessId,
                    app_name: until_nul(&info.strAppName),
                    service: (!service.is_empty()).then_some(service),
                }
            })
            .collect());
    }
    Err("the process list kept growing".into())
}

/// Whether this process runs with an elevated (administrator) token.
pub fn is_elevated() -> bool {
    let mut token = HANDLE::default();
    if unsafe { OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token) }.is_err() {
        return false;
    }
    let token = Owned(token);
    let mut elevation = TOKEN_ELEVATION::default();
    let mut length = 0u32;
    unsafe {
        GetTokenInformation(
            token.0,
            TokenElevation,
            Some((&raw mut elevation).cast()),
            size_of::<TOKEN_ELEVATION>() as u32,
            &mut length,
        )
    }
    .is_ok_and(|()| elevation.TokenIsElevated != 0)
}

#[cfg(test)]
mod tests {
    use std::net::{TcpListener, UdpSocket};

    use crate::Protocol;

    #[test]
    fn ports_are_read_in_network_order() {
        // 8080 is 0x1F90; the table stores 0x901F in its low 16 bits.
        assert_eq!(super::port_of(0x0000_901F), 8080);
        assert_eq!(super::port_of(0xFFFF_5000), 80);
    }

    #[test]
    fn finds_this_process_listening_on_a_tcp_port() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        assert!(super::port_owners(Protocol::Tcp, port).contains(&std::process::id()));
    }

    #[test]
    fn finds_this_process_on_an_ipv6_tcp_port() {
        let Ok(listener) = TcpListener::bind("[::1]:0") else {
            return; // No IPv6 loopback on this machine.
        };
        let port = listener.local_addr().unwrap().port();
        assert!(super::port_owners(Protocol::Tcp, port).contains(&std::process::id()));
    }

    #[test]
    fn finds_this_process_bound_to_a_udp_port() {
        let socket = UdpSocket::bind("127.0.0.1:0").unwrap();
        let port = socket.local_addr().unwrap().port();
        assert!(super::port_owners(Protocol::Udp, port).contains(&std::process::id()));
    }

    #[test]
    fn reads_this_process_image() {
        let path = super::image_path(std::process::id()).unwrap();
        assert_eq!(path, std::env::current_exe().unwrap());
    }

    #[test]
    fn finds_this_process_holding_a_file_open() {
        let path = std::env::temp_dir().join(format!("haskone-lock-{}.tmp", std::process::id()));
        let file = std::fs::File::create(&path).unwrap();
        let lockers = super::file_lockers(&path).unwrap();
        drop(file);
        let _ = std::fs::remove_file(&path);
        assert!(lockers.iter().any(|l| l.pid == std::process::id()));
    }

    #[test]
    fn lists_running_services_with_their_processes() {
        // The service manager itself always runs services in-process.
        let services = super::running_services();
        assert!(services.iter().any(|s| s.pid != 0 && !s.name.is_empty()));
    }
}
