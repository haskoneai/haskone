//! Site addresses, the hosts file and the certificate authority's trust
//! (milestone M2 of docs/project/phase-1-plan.md).

use haskone_core::CLI;
use std::fs;
use std::path::Path;

use haskone_core::hosts;
use haskone_core::sites::{Site, address};
use haskone_core::stack::Stack;
use haskone_platform::Error;

use crate::PLATFORM;

/// The web server whose ports the addresses use: Apache when it runs, else Nginx.
pub(crate) fn ports(stack: &Stack) -> Option<(u16, Option<u16>)> {
    stack.web_ports()
}

/// The names of `sites` the hosts file lists.
fn in_hosts(stack: &Stack, sites: &[Site]) -> Vec<String> {
    let text = PLATFORM
        .hosts_path()
        .ok()
        .and_then(|path| fs::read_to_string(path).ok())
        .unwrap_or_default();
    let listed = hosts::listed(&text, &stack.owner);
    sites
        .iter()
        .flat_map(|site| site.host_names(stack.domain()))
        .filter(|name| listed.contains(name))
        .collect()
}

/// Prints each site's addresses and what still needs doing for them.
pub fn describe(stack: &Stack) {
    let Some((http, https)) = ports(stack) else {
        return;
    };
    let (sites, skipped) = stack.sites();
    for skip in &skipped {
        println!("Skipped www/{}: {}.", skip.folder, skip.reason);
    }
    if sites.is_empty() {
        println!(
            "No sites yet: each folder in {} becomes one.",
            stack.www().display()
        );
        return;
    }
    let listed = in_hosts(stack, &sites);
    let scheme_port = https.map_or(("http", http), |port| ("https", port));
    println!("Sites:");
    for site in &sites {
        let test = format!("{}.{}", site.name, stack.domain());
        let note = if listed.contains(&test) {
            ""
        } else {
            concat!("  (needs `", haskone_brand::cli!(), " hosts`)")
        };
        println!(
            "  {:<16} {}   {}{note}",
            site.name,
            address(
                scheme_port.0,
                &format!("{}.localhost", site.name),
                scheme_port.1
            ),
            address(scheme_port.0, &test, scheme_port.1)
        );
    }
    let missing = sites
        .iter()
        .flat_map(|site| site.host_names(stack.domain()))
        .any(|n| !listed.contains(&n));
    if missing {
        println!(
            "The .localhost addresses work now. For .{}, run `{CLI} hosts` (asks for administrator approval once).",
            stack.domain()
        );
    }
    if https.is_some()
        && let Ok(authority) = stack.authority()
        && !PLATFORM.is_ca_trusted(authority.der()).unwrap_or(false)
    {
        println!("Browsers warn about the certificates until you run `{CLI} trust` once.");
    }
}

pub fn sites(stack: &Stack) -> Result<(), String> {
    describe(stack);
    Ok(())
}

/// Brings the hosts file's block in line with the sites. Asks for
/// administrator approval when this process may not write the file.
pub fn update_hosts(stack: &Stack, elevated_run: bool) -> Result<(), String> {
    let path = PLATFORM.hosts_path().map_err(|e| e.to_string())?;
    let (sites, _) = stack.sites();
    let names: Vec<String> = sites
        .iter()
        .flat_map(|site| site.host_names(stack.domain()))
        .collect();
    let text =
        fs::read_to_string(&path).map_err(|e| format!("cannot read {}: {e}", path.display()))?;
    let updated = hosts::apply(&text, &stack.owner, &names);
    let result_file = stack.run_dir().join("hosts-result.txt");
    if updated == text {
        return finish(
            elevated_run,
            &result_file,
            Ok(format!("The hosts file already lists {}.", list(&names))),
        );
    }
    if PLATFORM.is_elevated() {
        let written = fs::write(&path, &updated)
            .map(|()| format!("The hosts file now lists {}.", list(&names)))
            .map_err(|e| format!("cannot write {}: {e}", path.display()));
        return finish(elevated_run, &result_file, written);
    }
    if elevated_run {
        return Err("The elevated run has no administrator rights.".into());
    }
    println!("Windows will ask for administrator approval to change the hosts file.");
    let _ = fs::create_dir_all(stack.run_dir());
    let _ = fs::remove_file(&result_file);
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let args = vec![
        "--root".to_owned(),
        stack.root.to_string_lossy().into_owned(),
        "hosts".to_owned(),
        "--elevated".to_owned(),
    ];
    match PLATFORM.run_elevated(&exe, &args) {
        Ok(code) => {
            let said = fs::read_to_string(&result_file).unwrap_or_default();
            let _ = fs::remove_file(&result_file);
            if code == 0 {
                println!("{}", said.trim());
                Ok(())
            } else {
                Err(if said.is_empty() {
                    format!("The hosts file was not changed (exit code {code}).")
                } else {
                    said
                })
            }
        }
        Err(Error::NeedsHelper) => {
            Err("The hosts file was not changed: administrator approval was declined.".into())
        }
        Err(e) => Err(format!("The hosts file was not changed: {e}")),
    }
}

/// The elevated run has no console the user sees: it leaves its message in a file.
fn finish(
    elevated_run: bool,
    result_file: &Path,
    result: Result<String, String>,
) -> Result<(), String> {
    let message = match &result {
        Ok(text) | Err(text) => text.clone(),
    };
    if elevated_run {
        let _ = fs::write(result_file, &message);
    } else if result.is_ok() {
        println!("{message}");
    }
    result.map(|_| ())
}

fn list(names: &[String]) -> String {
    if names.is_empty() {
        "no sites".to_owned()
    } else {
        names.join(", ")
    }
}

pub fn trust(stack: &Stack) -> Result<(), String> {
    let authority = stack.authority().map_err(|p| p.message)?;
    if PLATFORM
        .is_ca_trusted(authority.der())
        .map_err(|e| e.to_string())?
    {
        println!("The certificate authority is already trusted.");
        return Ok(());
    }
    println!(
        "Windows will ask you to confirm installing the {} development certificate.",
        stack.owner
    );
    PLATFORM
        .trust_ca(authority.der())
        .map_err(|e| e.to_string())?;
    if PLATFORM.is_ca_trusted(authority.der()).unwrap_or(false) {
        println!(
            "Trusted. Chrome and Edge accept the sites' certificates now; restart them if they were open."
        );
        println!(
            "Firefox: set security.enterprise_roots.enabled to true in about:config to use the Windows certificates."
        );
        Ok(())
    } else {
        Err("The certificate authority was not trusted (the confirmation was declined).".into())
    }
}

pub fn untrust(stack: &Stack) -> Result<(), String> {
    // Authorities retired when the local domain changed go too.
    for der in haskone_core::certs::Authority::retired(&stack.path("ssl")) {
        if PLATFORM.is_ca_trusted(&der).unwrap_or(false) {
            PLATFORM.untrust_ca(&der).map_err(|e| e.to_string())?;
        }
    }
    let authority = stack.authority().map_err(|p| p.message)?;
    if !PLATFORM
        .is_ca_trusted(authority.der())
        .map_err(|e| e.to_string())?
    {
        println!("The certificate authority is not trusted; nothing to remove.");
        return Ok(());
    }
    PLATFORM
        .untrust_ca(authority.der())
        .map_err(|e| e.to_string())?;
    if PLATFORM.is_ca_trusted(authority.der()).unwrap_or(false) {
        Err("The certificate authority is still trusted (the confirmation was declined).".into())
    } else {
        println!(
            "Removed: browsers no longer trust the {} development certificates.",
            stack.owner
        );
        Ok(())
    }
}

/// `new <name>`: a new project in the projects folder, served at once.
pub(crate) fn new_project(stack: &Stack, name: Option<&str>) -> Result<(), String> {
    let name = name.ok_or_else(|| format!("Name the build: {} new <name>", haskone_core::CLI))?;
    let folder =
        haskone_core::new_project::create(&stack.www(), name).map_err(|r| r.to_string())?;
    println!("Made {}.", folder.display());
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::address;

    #[test]
    fn addresses_leave_out_the_usual_ports() {
        assert_eq!(address("https", "hello.test", 443), "https://hello.test/");
        assert_eq!(address("http", "hello.test", 80), "http://hello.test/");
        assert_eq!(
            address("https", "hello.localhost", 18443),
            "https://hello.localhost:18443/"
        );
    }
}
