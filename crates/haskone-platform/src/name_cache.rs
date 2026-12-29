//! The addresses Windows' own name cache holds for a name.

use std::ffi::c_void;
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};

const TYPE_A: u16 = 1;
const TYPE_AAAA: u16 = 28;
/// `DNS_QUERY_NO_WIRE_QUERY`: answered from this computer or not at all.
const CACHE_ONLY: u32 = 0x10;
/// `DnsFreeRecordList`.
const FREE_LIST: i32 = 1;

/// The start of a `DNS_RECORDW`, up to the address of the types asked for.
#[repr(C)]
struct Record {
    next: *const Record,
    name: *const u16,
    kind: u16,
    length: u16,
    flags: u32,
    ttl: u32,
    reserved: u32,
    data: [u8; 16],
}

// Declared here rather than through the `windows` crate: the workspace does
// not enable its DNS feature, and enabling it rebuilds every crate.
#[link(name = "dnsapi")]
unsafe extern "system" {
    fn DnsQuery_W(
        name: *const u16,
        kind: u16,
        options: u32,
        extra: *mut c_void,
        results: *mut *mut Record,
        reserved: *mut *mut c_void,
    ) -> i32;
    fn DnsFree(data: *mut c_void, kind: i32);
}

pub fn addresses(host: &str) -> Vec<IpAddr> {
    let name: Vec<u16> = host.encode_utf16().chain(Some(0)).collect();
    let mut found = Vec::new();
    for asked in [TYPE_A, TYPE_AAAA] {
        let mut list: *mut Record = std::ptr::null_mut();
        // SAFETY: `name` ends in a zero, `list` takes the answer and the
        // other pointers may be null.
        let status = unsafe {
            DnsQuery_W(
                name.as_ptr(),
                asked,
                CACHE_ONLY,
                std::ptr::null_mut(),
                &mut list,
                std::ptr::null_mut(),
            )
        };
        if list.is_null() {
            continue;
        }
        if status == 0 {
            let mut at: *const Record = list;
            while !at.is_null() {
                // SAFETY: records of the list are valid until it is freed
                // below. One may be shorter than `Record`, so only its
                // header is read, and the data only as far as its length.
                unsafe {
                    let (kind, length) = ((*at).kind, (*at).length);
                    let data = (&raw const (*at).data).cast::<u8>();
                    if kind == TYPE_A && length >= 4 {
                        found.push(Ipv4Addr::from(data.cast::<[u8; 4]>().read()).into());
                    } else if kind == TYPE_AAAA && length >= 16 {
                        found.push(Ipv6Addr::from(data.cast::<[u8; 16]>().read()).into());
                    }
                    at = (*at).next;
                }
            }
        }
        // SAFETY: `list` came from `DnsQuery_W` and is not used again.
        unsafe { DnsFree(list.cast(), FREE_LIST) };
    }
    found
}

#[cfg(test)]
mod tests {
    use super::addresses;

    #[test]
    fn a_name_never_looked_up_has_none() {
        assert!(addresses("never-looked-up.invalid").is_empty());
    }
}
