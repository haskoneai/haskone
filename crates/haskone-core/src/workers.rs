//! Workers: background commands that run with the stack, such as queue
//! workers and schedulers (docs/project/phase-1-plan.md, section 1). Each is a
//! `[[workers]]` entry in `haskone.toml`, run through the system's shell,
//! restarted when it ends and logged to `logs/worker-<name>.log`.
//!
//! Laragon keeps the same kind of command in `usr/Procfile`; [`parse_procfile`]
//! reads one for the import.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use serde::Deserialize;

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Worker {
    /// Letters, digits and hyphens; names the log (`worker-<name>.log`).
    pub name: String,
    /// The command line, as typed in a terminal.
    pub command: String,
    /// Off: listed but not started.
    pub enabled: bool,
    /// The site it belongs to: it then starts in the site's folder, with the
    /// site's PHP first on `PATH`.
    pub site: String,
    /// The working folder, relative to the stack's root unless absolute.
    /// Empty: the site's folder, else the root.
    pub cwd: PathBuf,
    /// A file of `NAME=value` lines added to the environment.
    pub env_file: PathBuf,
    /// Added to the environment after `env_file`.
    pub env: BTreeMap<String, String>,
}

impl Default for Worker {
    fn default() -> Self {
        Self {
            name: String::new(),
            command: String::new(),
            enabled: true,
            site: String::new(),
            cwd: PathBuf::new(),
            env_file: PathBuf::new(),
            env: BTreeMap::new(),
        }
    }
}

/// Problems with the `[[workers]]` entries: names, duplicates, empty commands.
pub fn check(workers: &[Worker]) -> Vec<String> {
    let mut problems = Vec::new();
    for (index, worker) in workers.iter().enumerate() {
        let valid = !worker.name.is_empty()
            && worker.name.len() <= 64
            && worker
                .name
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'-');
        if !valid {
            problems.push(format!(
                "[[workers]] {}: name {:?} must be letters, digits and hyphens",
                index + 1,
                worker.name
            ));
        } else if workers[..index]
            .iter()
            .any(|other| other.name.eq_ignore_ascii_case(&worker.name))
        {
            problems.push(format!("[[workers]] name {:?} is used twice", worker.name));
        }
        if worker.command.trim().is_empty() {
            problems.push(format!("[[workers]] {}: command is empty", worker.name));
        }
        if worker.command.contains(['\r', '\n']) {
            problems.push(format!(
                "[[workers]] {}: command must be one line",
                worker.name
            ));
        }
    }
    problems
}

/// Reads `NAME=value` lines; blank lines and `#` comments are skipped, and
/// one pair of surrounding quotes is removed from a value.
pub fn read_env_file(path: &Path) -> Result<Vec<(String, String)>, String> {
    let text =
        fs::read_to_string(path).map_err(|e| format!("cannot read {}: {e}", path.display()))?;
    Ok(text
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .filter_map(|line| {
            let line = line.strip_prefix("export ").unwrap_or(line);
            let (name, value) = line.split_once('=')?;
            let name = name.trim();
            is_env_name(name).then(|| (name.to_owned(), unquote(value.trim()).to_owned()))
        })
        .collect())
}

fn is_env_name(name: &str) -> bool {
    let mut bytes = name.bytes();
    bytes
        .next()
        .is_some_and(|b| b.is_ascii_alphabetic() || b == b'_')
        && bytes.all(|b| b.is_ascii_alphanumeric() || b == b'_')
}

fn unquote(value: &str) -> &str {
    for quote in ['"', '\''] {
        if let Some(inner) = value
            .strip_prefix(quote)
            .and_then(|v| v.strip_suffix(quote))
        {
            return inner;
        }
    }
    value
}

/// Reads Laragon's `Procfile`:
///
/// ```text
/// Program Name: autorun COMMANDS env_file=PATH PWD=FOLDER NAME=value NAME2="value with space"
/// ```
///
/// `autorun` turns the worker on. `PWD` (any case) and `env_file` set the
/// folder and the environment file; other `NAME=value` words go to the
/// environment, and the rest is the command. Lines starting with `#` or `;`
/// are comments. Relative paths are kept as written: Laragon resolves them
/// from its own folder, which `base` names.
pub fn parse_procfile(text: &str, base: &Path) -> Vec<Worker> {
    let mut workers: Vec<Worker> = Vec::new();
    for line in text.lines().map(str::trim) {
        if line.is_empty() || line.starts_with(['#', ';', '-']) {
            continue;
        }
        let Some((title, rest)) = line.split_once(':') else {
            continue;
        };
        // `C:\path` is not a title.
        if title.len() == 1 && rest.starts_with('\\') {
            continue;
        }
        let mut worker = Worker {
            name: unique(&workers, &slug(title)),
            enabled: false,
            ..Worker::default()
        };
        let mut command = Vec::new();
        for (index, word) in words(rest).into_iter().enumerate() {
            if index == 0 && word.text.eq_ignore_ascii_case("autorun") && !word.quoted {
                worker.enabled = true;
                continue;
            }
            if let Some((name, value)) = word.text.split_once('=').filter(|_| !word.quoted)
                && is_env_name(name)
            {
                let value = unquote(value).to_owned();
                if name.eq_ignore_ascii_case("pwd") {
                    worker.cwd = resolve(base, &value);
                } else if name.eq_ignore_ascii_case("env_file") {
                    worker.env_file = resolve(base, &value);
                } else {
                    worker.env.insert(name.to_owned(), value);
                }
                continue;
            }
            command.push(if word.quoted {
                format!("\"{}\"", word.text)
            } else {
                word.text
            });
        }
        worker.command = command.join(" ");
        if !worker.command.is_empty() {
            workers.push(worker);
        }
    }
    workers
}

fn resolve(base: &Path, value: &str) -> PathBuf {
    let path = PathBuf::from(value.replace('/', std::path::MAIN_SEPARATOR_STR));
    if path.is_absolute() || value.starts_with(['\\', '/']) {
        path
    } else {
        base.join(path)
    }
}

/// A worker name from a Procfile title: `TalkPika scheduler` gives `talkpika-scheduler`.
fn slug(title: &str) -> String {
    let mut out = String::new();
    for c in title.trim().chars() {
        if c.is_ascii_alphanumeric() {
            out.push(c.to_ascii_lowercase());
        } else if !out.ends_with('-') && !out.is_empty() {
            out.push('-');
        }
    }
    let out = out.trim_end_matches('-');
    let out: String = out.chars().take(48).collect();
    if out.is_empty() { "worker".into() } else { out }
}

fn unique(workers: &[Worker], name: &str) -> String {
    let taken = |candidate: &str| workers.iter().any(|w| w.name == candidate);
    if !taken(name) {
        return name.to_owned();
    }
    (2..)
        .map(|n| format!("{name}-{n}"))
        .find(|candidate| !taken(candidate))
        .unwrap()
}

struct Word {
    text: String,
    /// The whole word was in quotes.
    quoted: bool,
}

/// Splits at spaces outside double quotes. `NAME="a b"` stays one word with
/// its quotes, for [`unquote`].
fn words(text: &str) -> Vec<Word> {
    let mut out = Vec::new();
    let mut current = String::new();
    let mut quoted = false;
    let mut whole = false;
    for c in text.chars() {
        match c {
            '"' => {
                if !quoted && current.is_empty() {
                    whole = true;
                } else if quoted && whole {
                    // The closing quote of a quoted word.
                } else {
                    current.push(c);
                }
                quoted = !quoted;
            }
            c if c.is_whitespace() && !quoted => {
                if !current.is_empty() || whole {
                    out.push(Word {
                        text: std::mem::take(&mut current),
                        quoted: whole,
                    });
                }
                whole = false;
            }
            c => current.push(c),
        }
    }
    if !current.is_empty() || whole {
        out.push(Word {
            text: current,
            quoted: whole,
        });
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_laragons_example_lines() {
        let text = r#"
# Format:
; Program Name: autorun COMMANDS env_file=PATH_OF_FILE pwd=PATH_OF_WORKING_DIR
------------------------------------------------------------------------------
My Cool App: autorun node start $PORT PORT=9000 env_file=usr\my_file.env  PWD=usr/proj/myapp DB_HOST=1.2.3.4 DB_NAME="cool db"
Awesome Tool: "C:\Program Files\Tool\tool.exe" --serve
Queue: autorun php artisan queue:work --tries=3 PWD=C:\www\shop
"#;
        let base = Path::new("C:\\laragon");
        let workers = parse_procfile(text, base);
        assert_eq!(workers.len(), 3);
        let app = &workers[0];
        assert_eq!(app.name, "my-cool-app");
        assert!(app.enabled);
        assert_eq!(app.command, "node start $PORT");
        assert_eq!(app.env["PORT"], "9000");
        assert_eq!(app.env["DB_NAME"], "cool db");
        assert_eq!(app.env_file, base.join("usr").join("my_file.env"));
        assert_eq!(app.cwd, base.join("usr").join("proj").join("myapp"));

        let tool = &workers[1];
        assert!(!tool.enabled);
        assert_eq!(
            tool.command,
            "\"C:\\Program Files\\Tool\\tool.exe\" --serve"
        );

        let queue = &workers[2];
        assert_eq!(queue.command, "php artisan queue:work --tries=3");
        assert!(queue.env.is_empty());
        if cfg!(windows) {
            assert_eq!(queue.cwd, PathBuf::from("C:\\www\\shop"));
        }
        assert!(check(&workers).is_empty());
    }

    #[test]
    fn repeated_titles_get_their_own_names() {
        let workers = parse_procfile("A b: x\nA-b: y\n", Path::new("."));
        let names: Vec<&str> = workers.iter().map(|w| w.name.as_str()).collect();
        assert_eq!(names, ["a-b", "a-b-2"]);
    }

    #[test]
    fn checks_names_and_commands() {
        let workers = [
            Worker {
                name: "queue".into(),
                command: "php artisan queue:work".into(),
                ..Worker::default()
            },
            Worker {
                name: "Queue".into(),
                command: "x".into(),
                ..Worker::default()
            },
            Worker {
                name: "bad name".into(),
                command: String::new(),
                ..Worker::default()
            },
        ];
        let problems = check(&workers).join("\n");
        assert!(problems.contains("used twice"), "{problems}");
        assert!(problems.contains("letters, digits"), "{problems}");
        assert!(problems.contains("command is empty"), "{problems}");
    }

    #[test]
    fn reads_env_files() {
        let path = std::env::temp_dir().join(format!("haskone-env-{}", std::process::id()));
        fs::write(
            &path,
            "# comment\nAPP_ENV=local\nexport DB_HOST='127.0.0.1'\nQUOTED=\"a b\"\nnot valid\n1X=no\n",
        )
        .unwrap();
        let env = read_env_file(&path).unwrap();
        assert_eq!(
            env,
            [
                ("APP_ENV".into(), "local".into()),
                ("DB_HOST".into(), "127.0.0.1".into()),
                ("QUOTED".into(), "a b".into()),
            ]
        );
        fs::remove_file(path).unwrap();
    }
}
