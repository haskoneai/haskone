//! `settings` shows the settings the app's Localhost page changes, and
//! `set <setting> <value>` changes one (`haskone_core::settings`).

use haskone_core::CLI;
use std::path::Path;

use haskone_core::settings::{self, Setting};

use crate::load;

pub fn show(root: &Path) -> Result<(), String> {
    let now = settings::current(&load(root)?);
    let https = now
        .https_port
        .map_or_else(|| "0 (off)".to_owned(), |port| port.to_string());
    println!("http-port      {} ([{}] port)", now.http_port, now.web);
    println!("https-port     {https} ([{}] https_port)", now.web);
    println!("database-port  {}", now.database_port);
    println!("www            {}", now.www);
    println!("domain         {}", now.domain);
    Ok(())
}

pub fn set(root: &Path, args: &[String]) -> Result<(), String> {
    let names = Setting::ALL.map(Setting::name).join(", ");
    let (Some(name), Some(value)) = (args.first(), args.get(1)) else {
        return Err(format!("Usage: set <setting> <value>; settings: {names}"));
    };
    let setting = Setting::parse(name)
        .ok_or_else(|| format!("Unknown setting {name:?}; settings: {names}"))?;
    let stack = load(root)?;
    settings::apply(root, &stack, setting, value).map_err(|p| p.message)?;
    println!(
        "{} = {value}. A running stack takes it at its next start.",
        setting.name()
    );
    if setting == Setting::Domain {
        println!(
            "Run `{CLI} hosts` for the new names. With HTTPS on, the next start may make a new certificate authority: run `{CLI} trust` then."
        );
    }
    Ok(())
}
