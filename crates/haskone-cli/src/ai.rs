//! What the AI part of a stack does beside running its servers (`start ai`):
//! once the router answers, the sharing gateway opens and the local models
//! are put behind it. It runs without the web server; only builds shared on
//! the network are asked from that, wherever it is at the time.

use std::fs;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use haskone_core::share::gateway::{self, Gateway};
use haskone_core::stack::{CONFIG_FILE, Stack};
use haskone_core::{ai_link, freellmapi, llamacpp};

pub struct Servers {
    root: PathBuf,
    data: PathBuf,
    router: Option<u16>,
    local: Option<u16>,
    ready: Vec<String>,
    linked: bool,
    share: Option<Gateway>,
    /// The projects there were, and when the settings file was written, at
    /// the last look.
    seen: (Vec<String>, Option<SystemTime>),
}

/// What decides which builds can be shared and where they are asked from.
fn seen(root: &Path, stack: &Stack) -> (Vec<String>, Option<SystemTime>) {
    let written = fs::metadata(root.join(CONFIG_FILE)).and_then(|m| m.modified());
    (stack.project_names(), written.ok())
}

impl Servers {
    pub fn new(root: &Path, stack: &Stack) -> Self {
        Self {
            root: root.to_owned(),
            data: stack.path("data"),
            router: stack.freellmapi_port(),
            local: stack.llamacpp_port(),
            ready: Vec::new(),
            linked: false,
            share: None,
            seen: seen(root, stack),
        }
    }

    /// A server answers.
    pub fn ready(&mut self, name: &str) {
        self.ready.push(name.to_owned());
        let up = |program: &str| self.ready.iter().any(|n| n == program);
        let Some(router) = self.router.filter(|_| up(freellmapi::PROGRAM)) else {
            return;
        };
        let local = self.local.filter(|_| up(llamacpp::PROGRAM));
        // On 127.0.0.1 for the dashboard's Routing page, and on the network
        // while the owner has sharing on.
        if self.share.is_none()
            && let Ok(stack) = crate::load(&self.root)
        {
            self.share = share(&stack, router);
        }
        if let Some(port) = local.filter(|_| !self.linked) {
            self.linked = true;
            let data = self.data.clone();
            // A few local requests, on a thread of their own.
            std::thread::spawn(move || match ai_link::link_engine(&data, router, port) {
                Ok(true) => println!("llama.cpp is linked behind the AI router."),
                Ok(false) => {}
                Err(e) => println!("Note: could not link llama.cpp: {e}"),
            });
        }
    }

    /// The servers start again after a pause.
    pub fn again(&mut self) {
        self.ready.clear();
        self.linked = false;
    }

    /// Every few seconds: tells the gateway of projects that came or went,
    /// and of the web server when its settings changed.
    pub fn look(&mut self) {
        let Some(share) = &self.share else {
            return;
        };
        let Ok(stack) = crate::load(&self.root) else {
            return;
        };
        let now = seen(&self.root, &stack);
        if now != self.seen {
            self.seen = now;
            share.set_web(stack.shared_web());
            share.set_builds(stack.shareable());
        }
    }
}

/// Starts the sharing gateway; none, with a note, when its port is taken.
fn share(stack: &Stack, router: u16) -> Option<Gateway> {
    let now = time::OffsetDateTime::now_utc();
    let offset = time::UtcOffset::local_offset_at(now).map_or(0, time::UtcOffset::whole_seconds);
    let config = gateway::Config {
        data: stack.path("data"),
        router,
        program: std::env::current_exe().unwrap_or_default(),
        offset: i64::from(offset),
        web: stack.shared_web(),
    };
    match gateway::start(config) {
        Ok(gateway) => {
            gateway.set_builds(stack.shareable());
            if gateway.sharing() {
                println!("haskone AI is shared on the network.");
            }
            Some(gateway)
        }
        Err(e) => {
            println!("Note: AI sharing is not available: {e}");
            None
        }
    }
}

/// `ai-link`: llama.cpp behind the router, both of which must be running.
pub fn link(stack: &Stack) -> Result<(), String> {
    let router = stack
        .freellmapi_port()
        .ok_or("The AI router is not installed or is off in the settings file.")?;
    let name = haskone_core::catalog::ai_router_name();
    let data = stack.path("data");
    let port = stack
        .llamacpp_port()
        .ok_or("Nothing to link: install llama.cpp from the catalog.")?;
    if ai_link::link_engine(&data, router, port)? {
        println!("llama.cpp is linked: {name} serves its models by their names.");
    } else {
        println!("llama.cpp has no models yet; download one first.");
    }
    Ok(())
}
