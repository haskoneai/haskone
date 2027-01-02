//! Platform-neutral haskone dev-environment logic.
//!
//! Nothing in this crate may call an operating-system API directly: every OS
//! detail goes through `haskone-platform`. CI builds this crate on Windows,
//! macOS and Linux to keep it that way (docs/project/phase-1-plan.md, section 3).

/// The stack's command line as messages name it (`<stem>-dev`, after the
/// brand's program).
pub const CLI: &str = haskone_brand::cli!();

pub mod ai;
pub mod ai_chat;
pub mod ai_chats;
pub mod ai_connect;
mod ai_costs;
pub mod ai_link;
pub mod ai_logos;
pub mod ai_pause;
pub mod ai_programs;
pub mod ai_router;
pub mod ai_services;
pub mod ai_sessions;
pub mod ai_tokens;
pub mod ai_tools;
pub mod ai_usage;
pub mod apps;
pub mod attached;
pub mod board;
pub mod catalog;
pub mod certs;
pub mod chat_files;
mod clock;
pub mod diagnosis;
pub mod disk_use;
pub mod editors;
pub mod elsewhere;
pub mod figures;
pub mod frameworks;
pub mod freellmapi;
pub mod gui;
pub mod hosts;
pub mod install;
pub mod landing;
pub mod laragon;
pub mod llamacpp;
pub mod local_runners;
pub mod location;
pub mod model_library;
pub mod model_names;
pub mod new_project;
pub mod part;
mod ports;
pub mod run_state;
pub mod settings;
pub mod share;
pub mod sites;
pub mod stack;
pub mod studio_install;
pub mod supervisor;
pub mod templates;
pub mod tools;
pub mod versions;
pub mod web_log;
pub mod workers;
pub mod xampp;

pub use clock::now_utc;

/// The settings file, named after the brand's program (`haskone.toml`).
pub const CONFIG_FILE: &str = haskone_brand::config_file!();
