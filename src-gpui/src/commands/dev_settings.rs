//! The Localhost page's settings section, host side: the ports and sites
//! folder read from the stack (`haskone_core::settings`), and changes made
//! through `haskone-dev set`, which checks them and keeps the file's
//! comments.

use haskone_core::settings::{self, Setting};
use haskone_core::stack::Stack;

use super::dev_stack::{root, run_cli};
use crate::dev_page::DevSettings;
use crate::native_runtime::Host;

/// The settings as the page shows them, the sites folder in full.
pub(super) fn settings_of(stack: &Stack) -> DevSettings {
    let now = settings::current(stack);
    DevSettings {
        http_port: now.http_port,
        https_port: now.https_port,
        database_port: now.database_port,
        www: stack.www().display().to_string(),
        domain: now.domain,
    }
}

/// What the page may ask to set: a known setting, and a port of digits
/// (0 for HTTPS: off), or one of the local domains. The sites folder comes
/// from the folder picker.
fn port_request(setting: &str, value: &str) -> Option<Setting> {
    let setting = Setting::parse(setting).filter(|s| *s != Setting::Www)?;
    if setting == Setting::Domain {
        return haskone_core::sites::valid_domain(value).then_some(setting);
    }
    let digits = !value.is_empty() && value.len() <= 5 && value.bytes().all(|b| b.is_ascii_digit());
    digits.then_some(setting)
}

/// Sets a port, as `haskone-dev set` says it.
pub fn dev_stack_set(host: &Host, setting: &str, value: &str) -> Result<String, String> {
    let setting =
        port_request(setting, value).ok_or_else(|| argus_core::tr!("app.invalidRequest"))?;
    let root = root(host)?;
    run_cli(&root, &["set", setting.name(), value])
}

/// Makes a new project (`haskone-dev new <name>`); only a name the
/// command line accepts is passed on, so it can never be read as a switch.
pub fn dev_stack_new_project(host: &Host, name: &str) -> Result<String, String> {
    let name = name.trim();
    if !haskone_core::new_project::valid_name(name) {
        return Err(argus_core::tr!("app.invalidRequest"));
    }
    let root = root(host)?;
    run_cli(&root, &["new", name])
}

/// Asks for a new sites folder and sets it; nothing when the picker is
/// cancelled.
pub fn dev_stack_pick_www(host: &Host) -> Result<String, String> {
    let root = root(host)?;
    let Some(folder) = super::pick_path(host, true, None) else {
        return Ok(String::new());
    };
    run_cli(&root, &["set", Setting::Www.name(), &folder])
}

#[cfg(test)]
mod tests {
    use super::port_request;
    use haskone_core::settings::Setting;

    #[test]
    fn the_page_may_set_only_ports_of_digits() {
        assert_eq!(port_request("http-port", "8080"), Some(Setting::HttpPort));
        assert_eq!(port_request("https-port", "0"), Some(Setting::HttpsPort));
        assert_eq!(port_request("www", "C:/sites"), None);
        assert_eq!(port_request("domain", "internal"), Some(Setting::Domain));
        assert_eq!(port_request("domain", "com"), None);
        assert_eq!(port_request("http-port", "--root"), None);
        assert_eq!(port_request("http-port", "123456"), None);
        assert_eq!(port_request("colour", "1"), None);
    }
}
