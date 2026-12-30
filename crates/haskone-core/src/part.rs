//! The two parts of a stack, each started and stopped on its own: the web
//! server with PHP, the database, workers and apps, and the AI servers (the
//! router and llama.cpp) with the sharing gateway. Each has a supervisor of
//! its own and a folder that says how it runs: `run/` and `run/ai/`.

use std::path::{Path, PathBuf};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    Web,
    Ai,
}

impl Part {
    pub const ALL: [Part; 2] = [Part::Web, Part::Ai];

    /// The part a program of the stack belongs to, by the name its
    /// supervisor gives it.
    pub fn of(program: &str) -> Part {
        if crate::ai_programs::server(program).is_some() {
            Part::Ai
        } else {
            Part::Web
        }
    }

    /// The part a catalog service belongs to, by its id.
    pub fn of_service(id: &str) -> Part {
        if id == crate::freellmapi::ID || id == crate::llamacpp::ID {
            Part::Ai
        } else {
            Part::Web
        }
    }

    /// The part a command names: none stands for the web server.
    pub fn named(name: Option<&str>) -> Option<Part> {
        match name {
            None => Some(Part::Web),
            Some("ai") => Some(Part::Ai),
            Some(_) => None,
        }
    }

    /// What names the part to a command, after `start` or `stop`.
    pub fn argument(self) -> Option<&'static str> {
        match self {
            Part::Web => None,
            Part::Ai => Some("ai"),
        }
    }

    /// Where the part's supervisor writes its state and reads requests.
    pub fn run_dir(self, root: &Path) -> PathBuf {
        let run = root.join("run");
        match self {
            Part::Web => run,
            Part::Ai => run.join("ai"),
        }
    }

    /// The file in `logs/` a start in the background writes to.
    pub fn start_log(self) -> &'static str {
        match self {
            Part::Web => "start.log",
            Part::Ai => "start-ai.log",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Part;
    use std::path::Path;

    #[test]
    fn the_ai_servers_are_a_part_of_their_own() {
        assert_eq!(Part::of(crate::freellmapi::PROGRAM), Part::Ai);
        assert_eq!(Part::of(crate::llamacpp::PROGRAM), Part::Ai);
        assert_eq!(Part::of_service(crate::freellmapi::ID), Part::Ai);
        assert_eq!(Part::of_service("php"), Part::Web);
        for name in ["apache", "nginx", "database", "php-1", "worker-queue"] {
            assert_eq!(Part::of(name), Part::Web, "{name}");
        }
    }

    #[test]
    fn a_command_names_a_part_and_each_has_its_own_files() {
        for part in Part::ALL {
            assert_eq!(Part::named(part.argument()), Some(part));
        }
        assert_eq!(Part::named(Some("web2")), None);
        let root = Path::new("stack");
        assert_ne!(Part::Web.run_dir(root), Part::Ai.run_dir(root));
        assert_ne!(Part::Web.start_log(), Part::Ai.start_log());
    }
}
