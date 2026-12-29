//! How fast a device on the local network answers: one ICMP echo, as
//! `ping` sends, through `IcmpSendEcho`, which needs no administrator
//! rights. IPv4 only; many phones and some TVs do not answer at all.

use std::net::Ipv4Addr;
use std::time::Duration;

/// The round trip to `address` in milliseconds, or `None` when it does not
/// answer within `wait`.
#[cfg(windows)]
pub fn answer(address: Ipv4Addr, wait: Duration) -> Option<u32> {
    use windows::Win32::NetworkManagement::IpHelper::{
        ICMP_ECHO_REPLY, IcmpCloseHandle, IcmpCreateFile, IcmpSendEcho,
    };
    const SUCCESS: u32 = 0;
    let data = [0u8; 8];
    // Room for one reply, its data and an ICMP error, as the documentation asks.
    let mut reply = vec![0u8; std::mem::size_of::<ICMP_ECHO_REPLY>() + data.len() + 8];
    unsafe {
        let handle = IcmpCreateFile().ok()?;
        let count = IcmpSendEcho(
            handle,
            u32::from_ne_bytes(address.octets()),
            data.as_ptr().cast(),
            data.len() as u16,
            None,
            reply.as_mut_ptr().cast(),
            reply.len() as u32,
            wait.as_millis().min(u128::from(u32::MAX)) as u32,
        );
        let _ = IcmpCloseHandle(handle);
        if count == 0 {
            return None;
        }
        let first = reply.as_ptr().cast::<ICMP_ECHO_REPLY>().read_unaligned();
        (first.Status == SUCCESS).then_some(first.RoundTripTime)
    }
}

#[cfg(not(windows))]
pub fn answer(_address: Ipv4Addr, _wait: Duration) -> Option<u32> {
    None
}

#[cfg(all(test, windows))]
mod tests {
    use super::answer;
    use std::net::Ipv4Addr;
    use std::time::Duration;

    #[test]
    fn this_pc_answers_itself() {
        // The loopback address always answers, and fast.
        let time = answer(Ipv4Addr::LOCALHOST, Duration::from_secs(1));
        assert!(time.is_some_and(|ms| ms < 1000), "{time:?}");
    }
}
