//! The firewall rule that lets devices on the network reach the sharing
//! gateway: inbound TCP on its port, for the program that runs it, on
//! private networks only. Adding it needs administrator rights, so the
//! system asks the owner first (UAC, `Platform::run_elevated`); it is
//! added only when the owner turns sharing on.

use std::path::{Path, PathBuf};

use haskone_platform::Platform;

/// The rule's name in the firewall.
pub const RULE: &str = concat!(haskone_brand::product!(), " AI sharing");

/// The PowerShell script that replaces the rule with one for `program` on
/// `port` (one administrator prompt for both steps).
pub fn script(program: &Path, port: u16) -> String {
    let literal = |text: &str| format!("'{}'", text.replace('\'', "''"));
    format!(
        "$ErrorActionPreference = 'Stop'\n\
         Get-NetFirewallRule -DisplayName {rule} -ErrorAction SilentlyContinue | Remove-NetFirewallRule\n\
         New-NetFirewallRule -DisplayName {rule} -Direction Inbound -Action Allow -Protocol TCP \
         -LocalPort {port} -Profile Private -Program {program} | Out-Null\n",
        rule = literal(RULE),
        program = literal(&program.to_string_lossy()),
    )
}

/// `script` as PowerShell's `-EncodedCommand` takes it: Base64 of UTF-16LE,
/// so no quoting can change it on the way.
pub fn encoded(script: &str) -> String {
    let bytes: Vec<u8> = script.encode_utf16().flat_map(u16::to_le_bytes).collect();
    base64(&bytes)
}

fn base64(bytes: &[u8]) -> String {
    const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let n = (u32::from(chunk[0]) << 16)
            | (u32::from(*chunk.get(1).unwrap_or(&0)) << 8)
            | u32::from(*chunk.get(2).unwrap_or(&0));
        for i in 0..4 {
            if i <= chunk.len() {
                out.push(ALPHABET[((n >> (18 - 6 * i)) & 63) as usize] as char);
            } else {
                out.push('=');
            }
        }
    }
    out
}

fn powershell() -> PathBuf {
    let system =
        std::env::var_os("SystemRoot").map_or_else(|| PathBuf::from(r"C:\Windows"), PathBuf::from);
    system.join(r"System32\WindowsPowerShell\v1.0\powershell.exe")
}

/// Adds the rule, after the system asks the owner.
pub fn add(platform: &dyn Platform, program: &Path, port: u16) -> Result<(), String> {
    let args = [
        "-NoProfile",
        "-NonInteractive",
        "-WindowStyle",
        "Hidden",
        "-EncodedCommand",
        &encoded(&script(program, port)),
    ]
    .map(str::to_owned);
    match platform.run_elevated(&powershell(), &args) {
        Ok(0) => Ok(()),
        Ok(code) => Err(format!(
            "the firewall did not take the rule (exit code {code})"
        )),
        Err(haskone_platform::Error::NeedsHelper) => {
            Err("the administrator prompt was declined".to_owned())
        }
        Err(e) => Err(format!("cannot add the firewall rule: {e}")),
    }
}

#[cfg(test)]
mod tests {
    use super::{RULE, base64, encoded, script};
    use std::path::Path;

    #[test]
    fn the_rule_is_for_one_program_one_port_and_private_networks() {
        let text = script(Path::new(r"C:\Contoso's tools\haskone-dev.exe"), 31416);
        assert!(text.contains(&format!("-DisplayName '{RULE}'")));
        assert!(text.contains("-LocalPort 31416"));
        assert!(text.contains("-Profile Private"));
        assert!(text.contains("-Direction Inbound"));
        // A quote in the path is doubled inside PowerShell's literal.
        assert!(text.contains(r"-Program 'C:\Contoso''s tools\haskone-dev.exe'"));
    }

    #[test]
    fn base64_matches_the_standard() {
        assert_eq!(base64(b""), "");
        assert_eq!(base64(b"f"), "Zg==");
        assert_eq!(base64(b"fo"), "Zm8=");
        assert_eq!(base64(b"foobar"), "Zm9vYmFy");
        // "a" in UTF-16LE is 61 00.
        assert_eq!(encoded("a"), "YQA=");
    }
}
