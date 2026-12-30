//! llama.cpp (github.com/ggml-org/llama.cpp, MIT), haskone AI's engine for
//! models that run on this computer, installed from the catalog and run by
//! the stack as the server `llamacpp` on 127.0.0.1 only.
//!
//! `llama-server` runs in router mode (no model on its command line): it
//! lists the GGUF models in its cache, starts one when a request names it and
//! downloads new ones from Hugging Face (`POST /models`, `GET /models` for the
//! progress, `DELETE /models`). The cache is the stack's `data/models`
//! (`LLAMA_CACHE`), plain GGUF files, not the user's profile. Models are
//! named as on Hugging Face, `user/repo:QUANT`, and the router
//! (`crate::ai_link`) gets them all under those names.

use std::io::{BufRead, BufReader, Write};
use std::net::{Ipv4Addr, SocketAddr, TcpStream};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use serde::Deserialize;

use crate::supervisor::Program;

/// Its catalog id, `bin/` folder and `haskone.toml` section.
pub const ID: &str = "llamacpp";

/// The program's name among the stack's servers.
pub const PROGRAM: &str = "llamacpp";

/// Next to haskone AI's 31415 and the sharing gateway's 31416
/// (`ports::SHARE`); llama-server's own 8080 is the web server's.
pub const DEFAULT_PORT: u16 = 31417;

/// The program in an install folder.
pub const EXE: &str = "llama-server.exe";

/// Where to browse the models it can download.
pub const LIBRARY: &str = "https://huggingface.co/models?library=gguf&sort=trending";

/// The model folder under the stack's `data/`.
pub const MODELS: &str = "models";

/// `[llamacpp]` in `haskone.toml`.
#[derive(Debug, Clone, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Settings {
    /// Whether the stack runs it while it is installed.
    pub enabled: bool,
    pub port: u16,
    /// How many models may be loaded at once; the least recently used one
    /// is stopped to load another.
    pub models_max: u16,
    /// A folder of GGUF files the user already has, served besides the
    /// downloaded ones; empty: none.
    pub models_dir: String,
}

impl Settings {
    /// The port to run on. 31416 was the default until 2026-12-29 and is
    /// written in older `haskone.toml` files, but it is the sharing gateway's
    /// port, so the two could not run together: it reads as the new default.
    pub fn port(&self) -> u16 {
        if self.port == crate::ports::SHARE {
            DEFAULT_PORT
        } else {
            self.port
        }
    }
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            enabled: true,
            port: DEFAULT_PORT,
            models_max: 1,
            models_dir: String::new(),
        }
    }
}

/// The newest install in `bin/llamacpp/`, when there is one.
pub fn home(bin: &Path) -> Option<PathBuf> {
    crate::tools::newest(bin, ID, EXE)
}

/// The supervised program: `llama-server` in router mode on
/// 127.0.0.1:`port` with its models in `models` and, besides them, the files
/// in `own`; counted as started once its port answers.
pub fn program(
    home: &Path,
    models: &Path,
    own: Option<&Path>,
    settings: &Settings,
    port: u16,
    logs: &Path,
) -> Program {
    let own = own.map(|folder| {
        [
            "--models-dir".to_owned(),
            folder.to_string_lossy().into_owned(),
        ]
    });
    Program {
        name: PROGRAM.to_owned(),
        exe: home.join(EXE),
        args: vec![
            "--host".to_owned(),
            "127.0.0.1".to_owned(),
            "--port".to_owned(),
            port.to_string(),
            "--models-max".to_owned(),
            settings.models_max.max(1).to_string(),
        ]
        .into_iter()
        .chain(own.into_iter().flatten())
        .collect(),
        env: vec![(
            "LLAMA_CACHE".to_owned(),
            models.to_string_lossy().into_owned(),
        )],
        cwd: Some(home.to_path_buf()),
        log: logs.join(format!("{PROGRAM}.log")),
        ready_port: Some(port),
        stop: None,
        shell: None,
    }
}

/// Its OpenAI-compatible address.
pub fn api(port: u16) -> String {
    format!("http://127.0.0.1:{port}/v1")
}

/// Its own page in the browser (its chat).
pub fn dashboard(port: u16) -> String {
    format!("http://127.0.0.1:{port}")
}

/// A model in the cache, or one being downloaded.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Model {
    /// Its name, as requests name it (`user/repo:Q4_K_M`).
    pub name: String,
    /// Bytes on disk, when its file is there.
    pub size: u64,
    /// `unloaded`, `loading`, `loaded`, `sleeping`, `downloading`,
    /// `incomplete`.
    pub status: String,
    /// The last load or download failed.
    pub failed: bool,
    /// Bytes downloaded and to download, while downloading.
    pub done: u64,
    pub total: u64,
}

impl Model {
    /// Ready to answer requests (it loads when one names it).
    pub fn ready(&self) -> bool {
        matches!(
            self.status.as_str(),
            "unloaded" | "loading" | "loaded" | "sleeping"
        )
    }

    /// In memory, answering at once.
    pub fn loaded(&self) -> bool {
        matches!(self.status.as_str(), "loaded" | "sleeping")
    }

    /// Downloaded by llama.cpp (`user/repo:QUANT`), which can remove it; the
    /// others are files of the user's own folder.
    pub fn downloaded(&self) -> bool {
        self.name.contains('/')
    }
}

/// The models `GET /models` lists; `size` reads each file's length.
pub fn parse_models(body: &str, size: &dyn Fn(&str) -> u64) -> Vec<Model> {
    #[derive(Deserialize)]
    struct List {
        #[serde(default)]
        data: Vec<Entry>,
    }
    #[derive(Deserialize)]
    struct Entry {
        id: String,
        #[serde(default)]
        path: Option<String>,
        #[serde(default)]
        status: Option<Status>,
    }
    #[derive(Deserialize)]
    struct Status {
        #[serde(default)]
        value: String,
        #[serde(default)]
        failed: bool,
        #[serde(default)]
        progress: Option<std::collections::BTreeMap<String, Bytes>>,
    }
    #[derive(Deserialize)]
    struct Bytes {
        #[serde(default)]
        done: u64,
        #[serde(default)]
        total: u64,
    }
    let Ok(list) = serde_json::from_str::<List>(body) else {
        return Vec::new();
    };
    list.data
        .into_iter()
        // The image reader beside a model in the user's folder is not one.
        .filter(|entry| !entry.id.starts_with("mmproj"))
        .map(|entry| {
            let status = entry.status.unwrap_or(Status {
                value: String::new(),
                failed: false,
                progress: None,
            });
            let (done, total) = status
                .progress
                .iter()
                .flatten()
                .fold((0, 0), |(d, t), (_, b)| (d + b.done, t + b.total));
            Model {
                size: entry.path.as_deref().map_or(0, size),
                name: entry.id,
                status: status.value,
                failed: status.failed,
                done,
                total,
            }
        })
        .collect()
}

/// The models in the cache, none when the server does not answer.
pub fn models(port: u16) -> Option<Vec<Model>> {
    let answer = crate::ai::ask(port, "/models")?;
    let size = |path: &str| std::fs::metadata(path).map_or(0, |m| m.len());
    (answer.status == 200).then(|| parse_models(&answer.body, &size))
}

/// A model name from what the user typed: `user/repo` or `user/repo:QUANT`,
/// also pasted as a Hugging Face address. None for anything else, nothing
/// that could end the JSON or the request.
pub fn model_name(typed: &str) -> Option<String> {
    let name = typed.trim();
    let name = [
        "https://huggingface.co/",
        "http://huggingface.co/",
        "hf.co/",
    ]
    .iter()
    .find_map(|prefix| name.strip_prefix(prefix))
    .unwrap_or(name)
    .trim_end_matches('/');
    let (repo, quant) = name.split_once(':').unwrap_or((name, ""));
    let part = |s: &str| {
        !s.is_empty()
            && !s.starts_with(['-', '.'])
            && s.chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_'))
    };
    let (user, model) = repo.split_once('/')?;
    let fine = name.len() <= 200
        && part(user)
        && part(model)
        && (quant.is_empty() && !name.ends_with(':') || part(quant));
    fine.then(|| name.to_owned())
}

/// `?model=` with the name's `/` and `:` escaped.
fn query(name: &str) -> String {
    name.replace('/', "%2F").replace(':', "%3A")
}

/// Sends a request with a body and reads the status code of the answer.
fn send(port: u16, method: &str, path: &str, body: &str) -> Result<u16, String> {
    let address = SocketAddr::from((Ipv4Addr::LOCALHOST, port));
    let mut stream = TcpStream::connect_timeout(&address, Duration::from_millis(500))
        .map_err(|_| "llama.cpp does not answer; start the local server".to_owned())?;
    let _ = stream.set_read_timeout(Some(Duration::from_secs(30)));
    let _ = stream.set_write_timeout(Some(Duration::from_secs(5)));
    let head = format!(
        "{method} {path} HTTP/1.0\r\nHost: 127.0.0.1:{port}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        body.len()
    );
    stream
        .write_all(head.as_bytes())
        .and_then(|()| stream.write_all(body.as_bytes()))
        .map_err(|_| "llama.cpp closed the connection".to_owned())?;
    let mut line = String::new();
    BufReader::new(stream)
        .read_line(&mut line)
        .map_err(|_| "llama.cpp did not answer".to_owned())?;
    status_of(&line).ok_or_else(|| "llama.cpp did not answer".to_owned())
}

/// The status code of an HTTP answer's first line.
fn status_of(line: &str) -> Option<u16> {
    line.split_whitespace().nth(1)?.parse().ok()
}

/// Whether `model` is the one asked for: the same name, or the quant the
/// server picked for a name without one.
fn is_named(model: &Model, name: &str) -> bool {
    model.name == name
        || (!name.contains(':')
            && model
                .name
                .strip_prefix(name)
                .is_some_and(|rest| rest.starts_with(':')))
}

/// How a download stands, from one look at the list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Step {
    /// Not listed yet.
    Waiting,
    Downloading {
        done: u64,
        total: u64,
    },
    /// Ready, under this name.
    Done(String),
    Failed,
}

/// Where the download of `name` stands in `models`.
pub fn step(models: &[Model], name: &str) -> Step {
    let Some(model) = models.iter().find(|m| is_named(m, name)) else {
        return Step::Waiting;
    };
    if model.status == "downloading" {
        Step::Downloading {
            done: model.done,
            total: model.total,
        }
    } else if model.ready() && !model.failed {
        Step::Done(model.name.clone())
    } else {
        Step::Failed
    }
}

/// How a download the user cancelled ends (`pull`).
pub const CANCELLED: &str = "cancelled";

/// Downloads `name` from Hugging Face into the cache, calling `progress`
/// with the bytes done and to do about every second; returns the name the
/// model is served under once it is ready.
pub fn pull(port: u16, name: &str, progress: &mut dyn FnMut(u64, u64)) -> Result<String, String> {
    let name = model_name(name).ok_or("not a model name")?;
    let body = serde_json::json!({ "model": name }).to_string();
    match send(port, "POST", "/models", &body)? {
        200 => {}
        400 | 404 => return Err("Hugging Face has no GGUF model by that name".to_owned()),
        code => return Err(format!("llama.cpp refused the download (HTTP {code})")),
    }
    let started = Instant::now();
    let mut seen = false;
    loop {
        std::thread::sleep(Duration::from_secs(1));
        let list = models(port).ok_or("llama.cpp stopped answering")?;
        match step(&list, &name) {
            Step::Downloading { done, total } => {
                seen = true;
                progress(done, total);
            }
            Step::Done(served) => return Ok(served),
            Step::Failed => return Err("the download failed; see the llamacpp log".to_owned()),
            // `cancel` dropped it from the list.
            Step::Waiting if seen => return Err(CANCELLED.to_owned()),
            // The list may name it only once the first file is under way.
            Step::Waiting if started.elapsed() > Duration::from_secs(60) => {
                return Err("the download did not start".to_owned());
            }
            Step::Waiting => {}
        }
    }
}

/// Loads the model `name` into memory (`on`), or frees the memory it takes.
/// The name must be one the server lists.
pub fn set_loaded(port: u16, name: &str, on: bool) -> Result<(), String> {
    let list = models(port).ok_or("llama.cpp does not answer; start the local server")?;
    if !list.iter().any(|m| m.name == name && m.ready()) {
        return Err("llama.cpp has no such model".to_owned());
    }
    let path = if on { "/models/load" } else { "/models/unload" };
    let body = serde_json::json!({ "model": name }).to_string();
    match send(port, "POST", path, &body)? {
        200 => Ok(()),
        code => Err(format!("llama.cpp refused (HTTP {code})")),
    }
}

/// Stops the download of `name` and drops what it has fetched, under the
/// name the server gave it.
pub fn cancel(port: u16, name: &str) -> Result<(), String> {
    let list = models(port).ok_or("llama.cpp does not answer; start the local server")?;
    match list
        .iter()
        .find(|m| is_named(m, name) && m.status == "downloading")
    {
        Some(model) => remove(port, &model.name),
        // It ended meanwhile.
        None => Ok(()),
    }
}

/// Removes the model `name` from the cache.
pub fn remove(port: u16, name: &str) -> Result<(), String> {
    let name = model_name(name).ok_or("not a model name")?;
    match send(
        port,
        "DELETE",
        &format!("/models?model={}", query(&name)),
        "",
    )? {
        200 => Ok(()),
        404 => Err("llama.cpp has no such model".to_owned()),
        code => Err(format!("llama.cpp refused to remove it (HTTP {code})")),
    }
}

#[cfg(test)]
mod tests {
    use super::{Model, Settings, Step, model_name, parse_models, program, query, status_of, step};
    use std::path::Path;

    #[test]
    fn it_runs_on_this_computer_only_with_its_models_in_the_stack() {
        let s = Settings::default();
        let p = program(
            Path::new("D:/stack/bin/llamacpp/llamacpp-b13368"),
            Path::new("D:/stack/data/models"),
            None,
            &s,
            31416,
            Path::new("D:/stack/logs"),
        );
        let with_own = program(
            Path::new("D:/stack/bin/llamacpp/llamacpp-b13368"),
            Path::new("D:/stack/data/models"),
            Some(Path::new("D:/files")),
            &s,
            31416,
            Path::new("D:/stack/logs"),
        );
        assert_eq!(with_own.args[..6], p.args);
        assert_eq!(with_own.args[6..], ["--models-dir", "D:/files"]);
        assert_eq!(
            p.args,
            [
                "--host",
                "127.0.0.1",
                "--port",
                "31416",
                "--models-max",
                "1"
            ]
        );
        assert!(
            p.env
                .iter()
                .any(|(k, v)| k == "LLAMA_CACHE" && v.ends_with("models"))
        );
        assert_eq!(p.ready_port, Some(31416));
        assert!(s.enabled);
    }

    #[test]
    fn it_keeps_off_the_ports_of_the_router_and_the_sharing_gateway() {
        assert_eq!(Settings::default().port(), super::DEFAULT_PORT);
        assert_ne!(super::DEFAULT_PORT, crate::share::DEFAULT_PORT);
        assert_ne!(super::DEFAULT_PORT, crate::freellmapi::DEFAULT_PORT);
        // An older haskone.toml names 31416, the gateway's port.
        let old = Settings {
            port: crate::share::DEFAULT_PORT,
            ..Settings::default()
        };
        assert_eq!(old.port(), super::DEFAULT_PORT);
        let own = Settings {
            port: 40000,
            ..Settings::default()
        };
        assert_eq!(own.port(), 40000);
    }

    #[test]
    fn models_and_downloads_are_read_from_the_list() {
        let body = r#"{"data":[
            {"id":"ggml-org/gemma-3-4b-it-GGUF:Q4_K_M","path":"D:/m/a.gguf","status":{"value":"loaded","args":[]}},
            {"id":"bartowski/Llama-3.2-1B-Instruct-GGUF:Q4_K_M","status":{"value":"downloading","progress":{"https://x/a.gguf":{"done":100,"total":400},"https://x/b.gguf":{"done":1,"total":2}}}},
            {"id":"user/broken:Q8_0","status":{"value":"unloaded","failed":true,"exit_code":1}},
            {"id":"my-model-q4_k_m","path":"D:/files/my-model-q4_k_m.gguf","status":{"value":"unloaded"}},
            {"id":"mmproj-my-model-f16","status":{"value":"unloaded"}}
        ]}"#;
        let models = parse_models(body, &|_| 7);
        assert_eq!(models.len(), 4);
        assert!(models[0].loaded() && models[0].downloaded());
        assert!(!models[3].loaded() && !models[3].downloaded());
        assert_eq!(models[0].size, 7);
        assert!(models[0].ready());
        assert_eq!((models[1].done, models[1].total), (101, 402));
        assert_eq!(models[1].size, 0);
        assert!(models[2].failed);
        assert!(parse_models("not json", &|_| 0).is_empty());
    }

    #[test]
    fn a_download_is_followed_by_its_name_or_the_quant_picked() {
        let model = |name: &str, status: &str| Model {
            name: name.into(),
            status: status.into(),
            ..Model::default()
        };
        let list = [
            model("u/a-GGUF:Q4_K_M", "downloading"),
            model("u/b-GGUF:Q4_K_M", "unloaded"),
        ];
        assert!(matches!(step(&list, "u/a-GGUF"), Step::Downloading { .. }));
        assert_eq!(
            step(&list, "u/b-GGUF"),
            Step::Done("u/b-GGUF:Q4_K_M".into())
        );
        assert_eq!(step(&list, "u/b-GGUF:Q8_0"), Step::Waiting);
        assert_eq!(step(&list, "u/b"), Step::Waiting);
        assert_eq!(
            step(&[model("u/c:Q4_0", "incomplete")], "u/c:Q4_0"),
            Step::Failed
        );
    }

    #[test]
    fn hugging_face_names_and_addresses_are_accepted() {
        assert_eq!(
            model_name(" bartowski/Llama-3.2-1B-Instruct-GGUF:Q4_K_M ").as_deref(),
            Some("bartowski/Llama-3.2-1B-Instruct-GGUF:Q4_K_M")
        );
        assert_eq!(
            model_name("https://huggingface.co/ggml-org/gemma-3-4b-it-GGUF/").as_deref(),
            Some("ggml-org/gemma-3-4b-it-GGUF")
        );
        for typed in [
            "", "llama3.2", "a/b/c", "a b/c", "a/\"c", "-a/b", "a/b:", "a/b:c:d", "../x",
            "a/b\r\nc",
        ] {
            assert_eq!(model_name(typed), None, "{typed:?}");
        }
        assert_eq!(model_name(&format!("a/{}", "x".repeat(200))), None);
        assert_eq!(query("u/r:Q4_K_M"), "u%2Fr%3AQ4_K_M");
        assert_eq!(status_of("HTTP/1.1 200 OK"), Some(200));
    }
}
