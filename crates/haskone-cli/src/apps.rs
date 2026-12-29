//! `app <site> [on|proxy|off]`: serve a site as a Node app (`haskone_core::apps`).
//! `on` runs it with the stack on a port of its own and proxies the site's
//! addresses to it; `proxy` only proxies, to an app started elsewhere;
//! `off` serves the site from its folder again.

use haskone_core::CLI;
use std::net::{Ipv4Addr, Ipv6Addr, TcpListener};
use std::path::Path;

use haskone_core::apps;
use haskone_core::stack::{self, Stack};

use crate::load;

const USAGE: &str =
    "Usage: app <site> [on [--command <command>] [--port <port>] | proxy <port> | off]";

pub fn app(root: &Path, args: &[String]) -> Result<(), String> {
    let mut args = args.to_vec();
    let command = take_option(&mut args, "--command")?;
    let port = take_option(&mut args, "--port")?
        .map(|p| parse_port(&p))
        .transpose()?;
    let Some(site) = args.first().cloned() else {
        return Err(USAGE.into());
    };
    let stack = load(root)?;
    let (sites, _) = stack.sites();
    let Some(found) = sites.iter().find(|s| s.name == site) else {
        return Err(format!(
            "There is no site {site} in {}.",
            stack.www().display()
        ));
    };
    let section = ["sites", site.as_str()];
    let set = |key: &str, value: &str| {
        stack::set_setting(root, &section, key, value).map_err(|p| p.message)
    };
    let set_port = |value: u16| {
        stack::set_number(root, &section, "port", i64::from(value)).map_err(|p| p.message)
    };
    let next_start = if crate::running(root).is_some() {
        " The running stack takes it at its next start."
    } else {
        ""
    };
    match args.get(1).map(String::as_str) {
        None => {
            show(&stack, &site, &found.folder);
            Ok(())
        }
        Some("on") => {
            let command = match command {
                Some(command) => command,
                None => apps::detect(&found.folder)
                    .map(|d| d.command)
                    .ok_or_else(|| {
                        format!(
                            "{site} has no package.json with a dev or start script: name what runs it with --command \"...\"."
                        )
                    })?,
            };
            let port = match port {
                Some(port) => port,
                None => current_port(&stack, &site).map_or_else(|| free_port(&stack, &site), Ok)?,
            };
            set("command", &command)?;
            set_port(port)?;
            println!(
                "{site} runs `{}` with the stack and is served at {}.{next_start}",
                apps::command_line(&command, port),
                address(&stack, &site)
            );
            Ok(())
        }
        Some("proxy") => {
            let port = match port.or(args.get(2).map(|p| parse_port(p)).transpose()?) {
                Some(port) => port,
                None => return Err(USAGE.into()),
            };
            stack::clear_setting(root, &section, "command").map_err(|p| p.message)?;
            set_port(port)?;
            println!(
                "{} sends requests to 127.0.0.1:{port}; start the app yourself.{next_start}",
                address(&stack, &site)
            );
            Ok(())
        }
        Some("off") => {
            stack::clear_setting(root, &section, "command").map_err(|p| p.message)?;
            stack::clear_setting(root, &section, "port").map_err(|p| p.message)?;
            println!("{site} is served from its folder again.{next_start}");
            Ok(())
        }
        Some(other) => Err(format!("Unknown action {other:?}.\n{USAGE}")),
    }
}

fn show(stack: &Stack, site: &str, folder: &Path) {
    let configured = stack.apps().into_iter().find(|a| a.site == site);
    match configured {
        Some(apps::App {
            port,
            command: Some(command),
            ..
        }) => println!(
            "{site} runs `{}` with the stack, on port {port}.",
            apps::command_line(&command, port)
        ),
        Some(apps::App { port, .. }) => {
            println!("{site} is proxied to 127.0.0.1:{port}; the app is started elsewhere.");
        }
        None => match apps::detect(folder) {
            Some(found) => println!(
                "{site} looks like a Node app ({}). `{CLI} app {site} on` runs `{}` with the stack.",
                found.framework,
                found.command.replace(apps::PORT, "<port>")
            ),
            None => println!("{site} is served from its folder."),
        },
    }
}

fn current_port(stack: &Stack, site: &str) -> Option<u16> {
    stack
        .apps()
        .into_iter()
        .find(|a| a.site == site)
        .map(|a| a.port)
}

/// A port no server or other app of the stack uses and nothing listens on.
fn free_port(stack: &Stack, site: &str) -> Result<u16, String> {
    let mut taken: Vec<u16> = stack.ports().iter().map(|(port, _)| *port).collect();
    taken.extend(
        stack
            .apps()
            .iter()
            .filter(|a| a.site != site)
            .map(|a| a.port),
    );
    apps::free_port(&taken, |port| {
        TcpListener::bind((Ipv4Addr::LOCALHOST, port)).is_ok()
            && TcpListener::bind((Ipv6Addr::LOCALHOST, port)).is_ok()
    })
    .ok_or_else(|| "no free port for the app: give one with --port".to_owned())
}

fn address(stack: &Stack, site: &str) -> String {
    match stack.web_ports() {
        Some((http, _)) => haskone_core::sites::address("http", &format!("{site}.localhost"), http),
        None => format!("{site}.localhost (no web server is on)"),
    }
}

fn parse_port(text: &str) -> Result<u16, String> {
    text.parse::<u16>()
        .ok()
        .filter(|p| *p != 0)
        .ok_or_else(|| format!("{text} is not a port (1 to 65535)"))
}

fn take_option(args: &mut Vec<String>, name: &str) -> Result<Option<String>, String> {
    let Some(at) = args.iter().position(|a| a == name) else {
        return Ok(None);
    };
    if at + 1 >= args.len() {
        return Err(format!("{name} needs a value\n{USAGE}"));
    }
    let value = args.remove(at + 1);
    args.remove(at);
    Ok(Some(value))
}
