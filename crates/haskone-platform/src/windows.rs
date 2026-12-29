//! The Windows implementation; the queries about other programs are in
//! [`crate::win32`].

use std::os::windows::io::AsRawHandle;
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command};
use std::sync::OnceLock;

use windows::Win32::Foundation::{CloseHandle, HANDLE};
use windows::Win32::System::JobObjects::{
    AssignProcessToJobObject, CreateJobObjectW, JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE,
    JOBOBJECT_EXTENDED_LIMIT_INFORMATION, JobObjectExtendedLimitInformation,
    SetInformationJobObject, TerminateJobObject,
};

use super::{
    Error, Holder, HttpQueue, InterruptHandler, Platform, ProcessGroup, Protocol, Result,
    parse_http_queues, url_port,
};
use crate::win32;

/// No console window; a process group of its own, so console Ctrl+C events
/// stay with the supervisor.
const CREATE_NO_WINDOW: u32 = 0x0800_0000;
const CREATE_NEW_PROCESS_GROUP: u32 = 0x0000_0200;

/// The System process: HTTP.sys listens under it (IIS and other URL reservations).
const SYSTEM_PID: u32 = 4;

fn services() -> Vec<win32::Service> {
    win32::running_services()
}

/// A process named by its executable and, when it is one, its service.
fn holder(pid: u32, services: &[win32::Service]) -> Holder {
    let path = win32::image_path(pid);
    let name = match &path {
        Some(path) => path
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default(),
        None if pid == SYSTEM_PID => "System".to_owned(),
        None => String::new(),
    };
    let service = services
        .iter()
        .find(|s| s.pid == pid && pid != 0)
        .map(|s| s.name.clone());
    Holder {
        pid,
        name,
        path,
        service,
    }
}

pub struct Windows;

impl Platform for Windows {
    fn port_holders(&self, protocol: Protocol, port: u16) -> Result<Vec<Holder>> {
        // TCP: listeners only; UDP: any socket bound to the port.
        let pids = win32::port_owners(protocol, port);
        if pids.is_empty() {
            return Ok(Vec::new());
        }
        // Service names only matter when something holds the port: listing
        // services costs a round trip to the service manager.
        let services = services();
        Ok(pids.into_iter().map(|pid| holder(pid, &services)).collect())
    }

    /// `netsh http show servicestate view=requestq`, which any user may run.
    fn http_queues(&self, port: u16) -> Result<Vec<HttpQueue>> {
        let output = Command::new("netsh")
            .args([
                "http",
                "show",
                "servicestate",
                "view=requestq",
                "verbose=no",
            ])
            .creation_flags(CREATE_NO_WINDOW)
            .stdin(std::process::Stdio::null())
            .output()
            .map_err(|e| Error::Failed(format!("netsh: {e}")))?;
        if !output.status.success() {
            return Err(Error::Failed(format!(
                "netsh exited with {}",
                output.status
            )));
        }
        let text = String::from_utf8_lossy(&output.stdout);
        let queues: Vec<(Vec<u32>, Vec<String>)> = parse_http_queues(&text)
            .into_iter()
            .filter(|(_, urls)| urls.iter().any(|url| url_port(url) == Some(port)))
            .collect();
        if queues.is_empty() {
            return Ok(Vec::new());
        }
        let services = services();
        Ok(queues
            .into_iter()
            .map(|(pids, urls)| HttpQueue {
                holders: pids.into_iter().map(|pid| holder(pid, &services)).collect(),
                urls: urls
                    .into_iter()
                    .filter(|url| url_port(url) == Some(port))
                    .collect(),
            })
            .collect())
    }

    /// Through the Restart Manager: the processes with the file open, named
    /// as the port holders are.
    fn file_lockers(&self, path: &Path) -> Result<Vec<Holder>> {
        let lockers = win32::file_lockers(path)
            .map_err(|e| Error::Failed(format!("Restart Manager: {e}")))?;
        let mut pids: Vec<u32> = lockers.iter().map(|l| l.pid).collect();
        pids.sort_unstable();
        pids.dedup();
        Ok(pids
            .into_iter()
            .map(|pid| {
                let locker = lockers.iter().find(|l| l.pid == pid);
                let path = win32::image_path(pid);
                let name = path
                    .as_ref()
                    .and_then(|p| p.file_name())
                    .map(|n| n.to_string_lossy().into_owned())
                    .or_else(|| locker.map(|l| l.app_name.clone()))
                    .unwrap_or_default();
                Holder {
                    pid,
                    name,
                    path,
                    service: locker.and_then(|l| l.service.clone()),
                }
            })
            .collect())
    }

    fn process_path(&self, pid: u32) -> Result<Option<PathBuf>> {
        Ok(win32::image_path(pid))
    }

    fn end_process(&self, pid: u32, expected: &Path) -> Result<()> {
        use windows::Win32::System::Threading::{
            OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION, PROCESS_TERMINATE, TerminateProcess,
        };
        if pid == 0 || pid == SYSTEM_PID || pid == std::process::id() {
            return Err(Error::Failed(format!("process {pid} cannot be ended here")));
        }
        let access = PROCESS_TERMINATE | PROCESS_QUERY_LIMITED_INFORMATION;
        let handle = unsafe { OpenProcess(access, false, pid) }
            .map_err(|e| Error::Failed(format!("cannot open process {pid}: {e}")))?;
        let handle = Handle(handle);
        // Checked through the open handle's PID: the handle keeps this
        // process object alive, so the ID cannot move to another process now.
        let running = win32::image_path(pid);
        let same = running.as_deref().is_some_and(|running| {
            running
                .as_os_str()
                .eq_ignore_ascii_case(expected.as_os_str())
        });
        if !same {
            return Err(Error::Failed(format!(
                "process {pid} is no longer {}",
                expected.display()
            )));
        }
        unsafe { TerminateProcess(handle.0, 1) }
            .map_err(|e| Error::Failed(format!("cannot end process {pid}: {e}")))
    }

    fn prepare(&self, command: &mut Command) {
        command.creation_flags(CREATE_NO_WINDOW | CREATE_NEW_PROCESS_GROUP);
    }

    fn contain(&self, child: &Child) -> Result<Box<dyn ProcessGroup>> {
        let failed = |what: &str, e: windows::core::Error| Error::Failed(format!("{what}: {e}"));
        let job = unsafe { CreateJobObjectW(None, None) }.map_err(|e| failed("job object", e))?;
        let group = Job(job);
        let mut limits = JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default();
        limits.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
        unsafe {
            SetInformationJobObject(
                group.0,
                JobObjectExtendedLimitInformation,
                (&raw const limits).cast(),
                size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>() as u32,
            )
        }
        .map_err(|e| failed("job limits", e))?;
        let process = HANDLE(child.as_raw_handle());
        unsafe { AssignProcessToJobObject(group.0, process) }
            .map_err(|e| failed("job assignment", e))?;
        Ok(Box::new(group))
    }

    fn on_interrupt(&self, handler: InterruptHandler) -> Result<()> {
        if INTERRUPT.set(handler).is_err() {
            return Err(Error::Failed("an interrupt handler is already set".into()));
        }
        // A program started by one that ignores Ctrl+C inherits that
        // setting (some shells and tool runners set it), and then Ctrl+C
        // never reaches a handler: take it back.
        unsafe { SetConsoleCtrlHandler(None, 0) };
        if unsafe { SetConsoleCtrlHandler(Some(console_event), 1) } == 0 {
            return Err(Error::Failed(std::io::Error::last_os_error().to_string()));
        }
        Ok(())
    }

    fn hosts_path(&self) -> Result<PathBuf> {
        let windows = std::env::var_os("SystemRoot").unwrap_or_else(|| r"C:\Windows".into());
        Ok(PathBuf::from(windows).join(r"System32\drivers\etc\hosts"))
    }

    fn is_elevated(&self) -> bool {
        win32::is_elevated()
    }

    fn run_elevated(&self, exe: &Path, args: &[String]) -> Result<i32> {
        elevate::run(exe, args)
    }

    fn is_ca_trusted(&self, der: &[u8]) -> Result<bool> {
        trust::contains(der)
    }

    fn trust_ca(&self, der: &[u8]) -> Result<()> {
        trust::add(der)
    }

    fn untrust_ca(&self, der: &[u8]) -> Result<()> {
        trust::remove(der)
    }

    /// `cmd /D /S /C "<line>"`, passed as typed: Rust's own quoting of an
    /// argument (backslash-escaped quotes) is not what cmd reads, and lines
    /// from a Procfile carry quoted paths. `/D` skips AutoRun commands; `/S`
    /// makes cmd drop exactly the outer pair of quotes.
    fn shell(&self, line: &str) -> Command {
        let comspec = std::env::var_os("ComSpec").unwrap_or_else(|| "cmd.exe".into());
        let mut command = Command::new(comspec);
        command.raw_arg(format!("/D /S /C \"{line}\""));
        command
    }

    /// No console (a closing console or pseudo-terminal does not end it),
    /// its own Ctrl+C group, and out of the caller's job object when that
    /// job allows it. `taskkill /T` follows parent IDs, so a caller that
    /// must survive it starts this from a helper that exits at once.
    fn spawn_detached(&self, mut command: Command) -> std::io::Result<Child> {
        const DETACHED_PROCESS: u32 = 0x0000_0008;
        const CREATE_BREAKAWAY_FROM_JOB: u32 = 0x0100_0000;
        let flags = DETACHED_PROCESS | CREATE_NEW_PROCESS_GROUP;
        command.creation_flags(flags | CREATE_BREAKAWAY_FROM_JOB);
        match command.spawn() {
            // A job that does not allow breaking away refuses the flag.
            Err(e) if e.raw_os_error() == Some(5) => {
                command.creation_flags(flags);
                command.spawn()
            }
            other => other,
        }
    }
}

/// Starting a program as administrator through the UAC prompt.
mod elevate {
    use std::path::Path;

    use windows::Win32::Foundation::{CloseHandle, ERROR_CANCELLED};
    use windows::Win32::System::Threading::{GetExitCodeProcess, INFINITE, WaitForSingleObject};
    use windows::Win32::UI::Shell::{
        SEE_MASK_NOASYNC, SEE_MASK_NOCLOSEPROCESS, SHELLEXECUTEINFOW, ShellExecuteExW,
    };
    use windows::Win32::UI::WindowsAndMessaging::SW_HIDE;
    use windows::core::PCWSTR;

    use crate::{Error, Result};

    fn wide(text: &str) -> Vec<u16> {
        text.encode_utf16().chain(Some(0)).collect()
    }

    /// Quotes one argument the way `CommandLineToArgvW` reads it back.
    pub fn quote(arg: &str) -> String {
        if !arg.is_empty() && !arg.contains([' ', '\t', '"']) {
            return arg.to_owned();
        }
        let mut out = String::from('"');
        let mut backslashes = 0;
        for c in arg.chars() {
            match c {
                '\\' => backslashes += 1,
                '"' => {
                    out.extend(std::iter::repeat_n('\\', backslashes * 2 + 1));
                    out.push('"');
                    backslashes = 0;
                }
                _ => {
                    out.extend(std::iter::repeat_n('\\', backslashes));
                    out.push(c);
                    backslashes = 0;
                }
            }
        }
        out.extend(std::iter::repeat_n('\\', backslashes * 2));
        out.push('"');
        out
    }

    pub fn run(exe: &Path, args: &[String]) -> Result<i32> {
        let verb = wide("runas");
        let file = wide(&exe.to_string_lossy());
        let parameters = wide(&args.iter().map(|a| quote(a)).collect::<Vec<_>>().join(" "));
        let mut info = SHELLEXECUTEINFOW {
            cbSize: size_of::<SHELLEXECUTEINFOW>() as u32,
            fMask: SEE_MASK_NOCLOSEPROCESS | SEE_MASK_NOASYNC,
            lpVerb: PCWSTR(verb.as_ptr()),
            lpFile: PCWSTR(file.as_ptr()),
            lpParameters: PCWSTR(parameters.as_ptr()),
            nShow: SW_HIDE.0,
            ..Default::default()
        };
        if let Err(e) = unsafe { ShellExecuteExW(&mut info) } {
            if e.code() == ERROR_CANCELLED.to_hresult() {
                return Err(Error::NeedsHelper);
            }
            return Err(Error::Failed(format!(
                "cannot start {}: {e}",
                exe.display()
            )));
        }
        if info.hProcess.is_invalid() {
            return Err(Error::Failed("the elevated program gave no process".into()));
        }
        let mut code = 0u32;
        unsafe {
            WaitForSingleObject(info.hProcess, INFINITE);
            let read = GetExitCodeProcess(info.hProcess, &mut code);
            let _ = CloseHandle(info.hProcess);
            read.map_err(|e| Error::Failed(e.to_string()))?;
        }
        Ok(code as i32)
    }

    #[cfg(test)]
    mod tests {
        use super::quote;

        #[test]
        fn quotes_like_the_c_runtime_reads() {
            assert_eq!(quote("plain"), "plain");
            assert_eq!(quote(r"C:\Program Files\x"), r#""C:\Program Files\x""#);
            assert_eq!(quote(r"C:\dir with space\"), r#""C:\dir with space\\""#);
            assert_eq!(quote(r#"say "hi""#), r#""say \"hi\"""#);
            assert_eq!(quote(""), r#""""#);
        }
    }
}

/// The current user's trusted root certificates.
mod trust {
    use windows::Win32::Security::Cryptography::{
        CERT_CONTEXT, CERT_OPEN_STORE_FLAGS, CERT_QUERY_ENCODING_TYPE,
        CERT_STORE_ADD_REPLACE_EXISTING, CERT_STORE_PROV_SYSTEM_W, CERT_STORE_READONLY_FLAG,
        CERT_SYSTEM_STORE_CURRENT_USER_ID, CERT_SYSTEM_STORE_LOCATION_SHIFT,
        CertAddEncodedCertificateToStore, CertCloseStore, CertDeleteCertificateFromStore,
        CertDuplicateCertificateContext, CertEnumCertificatesInStore, CertOpenStore, HCERTSTORE,
        PKCS_7_ASN_ENCODING, X509_ASN_ENCODING,
    };
    use windows::core::PCWSTR;

    use crate::{Error, Result};

    struct Store(HCERTSTORE);

    impl Drop for Store {
        fn drop(&mut self) {
            let _ = unsafe { CertCloseStore(Some(self.0), 0) };
        }
    }

    fn open(read_only: bool) -> Result<Store> {
        let name: Vec<u16> = "ROOT".encode_utf16().chain(Some(0)).collect();
        let mut flags = CERT_SYSTEM_STORE_CURRENT_USER_ID << CERT_SYSTEM_STORE_LOCATION_SHIFT;
        if read_only {
            flags |= CERT_STORE_READONLY_FLAG.0;
        }
        unsafe {
            CertOpenStore(
                CERT_STORE_PROV_SYSTEM_W,
                CERT_QUERY_ENCODING_TYPE(0),
                None,
                CERT_OPEN_STORE_FLAGS(flags),
                Some(PCWSTR(name.as_ptr()).0.cast()),
            )
        }
        .map(Store)
        .map_err(|e| Error::Failed(format!("cannot open the trusted root store: {e}")))
    }

    /// Calls `found` with the store's entry for `der`, if there is one.
    fn find<T>(
        store: &Store,
        der: &[u8],
        found: impl FnOnce(*const CERT_CONTEXT) -> T,
    ) -> Option<T> {
        let mut current: *const CERT_CONTEXT = std::ptr::null();
        loop {
            current = unsafe { CertEnumCertificatesInStore(store.0, Some(current)) };
            if current.is_null() {
                return None;
            }
            let context = unsafe { &*current };
            let encoded = unsafe {
                std::slice::from_raw_parts(context.pbCertEncoded, context.cbCertEncoded as usize)
            };
            if encoded == der {
                // Keep a reference of our own: the enumeration's ends with the loop.
                let own = unsafe { CertDuplicateCertificateContext(Some(current)) };
                let result = found(own);
                return Some(result);
            }
        }
    }

    pub fn contains(der: &[u8]) -> Result<bool> {
        let store = open(true)?;
        Ok(find(&store, der, |context| unsafe {
            let _ =
                windows::Win32::Security::Cryptography::CertFreeCertificateContext(Some(context));
        })
        .is_some())
    }

    pub fn add(der: &[u8]) -> Result<()> {
        let store = open(false)?;
        unsafe {
            CertAddEncodedCertificateToStore(
                Some(store.0),
                X509_ASN_ENCODING | PKCS_7_ASN_ENCODING,
                der,
                CERT_STORE_ADD_REPLACE_EXISTING,
                None,
            )
        }
        .map_err(|e| Error::Failed(format!("the certificate was not added: {e}")))
    }

    pub fn remove(der: &[u8]) -> Result<()> {
        let store = open(false)?;
        match find(&store, der, |context| unsafe {
            CertDeleteCertificateFromStore(context)
        }) {
            None => Ok(()),
            Some(result) => {
                result.map_err(|e| Error::Failed(format!("the certificate was not removed: {e}")))
            }
        }
    }
}

/// A handle closed when dropped.
struct Handle(HANDLE);

impl Drop for Handle {
    fn drop(&mut self) {
        let _ = unsafe { CloseHandle(self.0) };
    }
}

/// A job object that ends its processes when ended or closed.
struct Job(HANDLE);

// SAFETY: a job handle may be used and closed from any thread.
unsafe impl Send for Job {}

impl ProcessGroup for Job {
    fn terminate(&self) -> Result<()> {
        unsafe { TerminateJobObject(self.0, 1) }.map_err(|e| Error::Failed(e.to_string()))
    }

    fn usage(&self) -> Option<super::Usage> {
        use windows::Win32::System::JobObjects::{
            JOBOBJECT_BASIC_ACCOUNTING_INFORMATION, JobObjectBasicAccountingInformation,
            JobObjectBasicProcessIdList, QueryInformationJobObject,
        };
        use windows::Win32::System::ProcessStatus::{
            K32GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS,
        };
        use windows::Win32::System::Threading::{OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION};
        let mut accounting = JOBOBJECT_BASIC_ACCOUNTING_INFORMATION::default();
        unsafe {
            QueryInformationJobObject(
                Some(self.0),
                JobObjectBasicAccountingInformation,
                (&raw mut accounting).cast(),
                size_of::<JOBOBJECT_BASIC_ACCOUNTING_INFORMATION>() as u32,
                None,
            )
        }
        .ok()?;
        // In 100-nanosecond units.
        let ticks = accounting
            .TotalUserTime
            .saturating_add(accounting.TotalKernelTime);
        let cpu = std::time::Duration::from_nanos(u64::try_from(ticks).unwrap_or(0) * 100);
        // JOBOBJECT_BASIC_PROCESS_ID_LIST: two u32 counts, then the IDs
        // (pointer-sized). Room for 256 processes is plenty for a server.
        const ROOM: usize = 256;
        let mut list = [0usize; 1 + ROOM];
        let memory = match unsafe {
            QueryInformationJobObject(
                Some(self.0),
                JobObjectBasicProcessIdList,
                list.as_mut_ptr().cast(),
                size_of_val(&list) as u32,
                None,
            )
        } {
            Ok(()) => {
                // The first word holds NumberOfAssignedProcesses (low) and
                // NumberOfProcessIdsInList (high) on 64-bit Windows.
                let listed = ((list[0] as u64 >> 32) as usize).min(ROOM);
                list[1..=listed]
                    .iter()
                    .filter_map(|&pid| {
                        let pid = u32::try_from(pid).ok()?;
                        let handle =
                            unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) }
                                .ok()?;
                        let handle = Handle(handle);
                        let mut counters = PROCESS_MEMORY_COUNTERS {
                            cb: size_of::<PROCESS_MEMORY_COUNTERS>() as u32,
                            ..Default::default()
                        };
                        unsafe { K32GetProcessMemoryInfo(handle.0, &raw mut counters, counters.cb) }
                            .as_bool()
                            .then_some(counters.WorkingSetSize as u64)
                    })
                    .sum()
            }
            Err(_) => 0,
        };
        Some(super::Usage { cpu, memory })
    }
}

impl Drop for Job {
    fn drop(&mut self) {
        let _ = unsafe { CloseHandle(self.0) };
    }
}

static INTERRUPT: OnceLock<InterruptHandler> = OnceLock::new();

const CTRL_CLOSE_EVENT: u32 = 2;

// Declared here rather than through the `windows` crate: the workspace does
// not enable its console feature, and enabling it rebuilds every crate.
#[link(name = "kernel32")]
unsafe extern "system" {
    fn SetConsoleCtrlHandler(
        handler: Option<unsafe extern "system" fn(u32) -> i32>,
        add: i32,
    ) -> i32;
}

unsafe extern "system" fn console_event(event: u32) -> i32 {
    if let Some(handler) = INTERRUPT.get() {
        handler();
        if event == CTRL_CLOSE_EVENT {
            // Windows ends the process when this returns: give the
            // supervisor time to stop the servers in order first.
            std::thread::sleep(std::time::Duration::from_secs(4));
        }
        return 1;
    }
    0
}
