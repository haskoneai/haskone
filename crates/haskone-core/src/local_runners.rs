//! The other apps on this computer that run AI models, open or not:
//! Ollama, LM Studio, Jan, GPT4All and KoboldCpp, and the GGUF models each
//! keeps, with those in Hugging Face's shared cache. Found by where their
//! installers put them. Only file names and sizes are read, plus Ollama's
//! manifests and LM Studio's setting for its model folder, which say the
//! same about files whose names do not; nothing here runs or changes them.
//! Apps that answer on a port are `crate::ai`'s.

use std::fs;
use std::path::{Component, Path, PathBuf};

use serde::Deserialize;

/// Hugging Face's cache, which many programs share: not an app.
pub const CACHE: &str = "huggingface";

/// An app that runs models, or what one left on the disk.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Runner {
    /// As `crate::ai_programs` and `crate::ai` call it.
    pub id: &'static str,
    pub name: &'static str,
    /// Its program; none when only its models are here.
    pub program: Option<PathBuf>,
    /// By name.
    pub models: Vec<Kept>,
}

/// A model another app keeps.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Kept {
    /// `llama3.2:1b` in Ollama, else the publisher and the file's name.
    pub name: String,
    pub size: u64,
}

/// The folders the search looks in, as the environment names them.
#[derive(Debug, Clone, Default)]
pub struct Places {
    pub path: Vec<PathBuf>,
    pub home: Option<PathBuf>,
    /// `%APPDATA%`.
    pub app_data: Option<PathBuf>,
    pub local_app_data: Option<PathBuf>,
    pub program_files: Option<PathBuf>,
    /// `OLLAMA_MODELS`, where the user moved Ollama's models.
    pub ollama_models: Option<PathBuf>,
    /// Hugging Face's cache, where the user moved it (`HF_HUB_CACHE`,
    /// `HF_HOME`).
    pub hub_cache: Option<PathBuf>,
}

impl Places {
    /// This process's (Windows only; elsewhere none, so nothing is found).
    pub fn here() -> Self {
        if !cfg!(windows) {
            return Self::default();
        }
        let var = |name: &str| {
            std::env::var_os(name)
                .filter(|v| !v.is_empty())
                .map(PathBuf::from)
        };
        Self {
            path: std::env::var_os("PATH")
                .map(|p| std::env::split_paths(&p).collect())
                .unwrap_or_default(),
            home: var("USERPROFILE"),
            app_data: var("APPDATA"),
            local_app_data: var("LOCALAPPDATA"),
            program_files: var("ProgramFiles"),
            ollama_models: var("OLLAMA_MODELS"),
            hub_cache: var("HF_HUB_CACHE").or_else(|| var("HF_HOME").map(|h| h.join("hub"))),
        }
    }

    fn in_path(&self, file: &str) -> Option<PathBuf> {
        self.path.iter().map(|f| f.join(file)).find(|p| p.is_file())
    }
}

/// The apps that are installed or left models here, and Hugging Face's
/// cache when it has GGUF models.
pub fn find(places: &Places) -> Vec<Runner> {
    let home = |rest: &str| places.home.as_ref().map(|d| d.join(rest));
    let app_data = |rest: &str| places.app_data.as_ref().map(|d| d.join(rest));
    let local = |rest: &str| places.local_app_data.as_ref().map(|d| d.join(rest));
    let programs = |rest: &str| places.program_files.as_ref().map(|d| d.join(rest));
    let first = |all: Vec<Option<PathBuf>>| all.into_iter().flatten().find(|p| p.is_file());

    let all = [
        Runner {
            id: "ollama",
            name: "Ollama",
            // Its tray app starts the server; the command alone does not.
            program: first(vec![
                local("Programs/Ollama/ollama app.exe"),
                programs("Ollama/ollama app.exe"),
                local("Programs/Ollama/ollama.exe"),
                places.in_path("ollama.exe"),
            ]),
            models: places
                .ollama_models
                .clone()
                .or_else(|| home(".ollama/models"))
                .map(|folder| ollama_models(&folder))
                .unwrap_or_default(),
        },
        Runner {
            id: "lmstudio",
            name: "LM Studio",
            program: first(vec![
                local("Programs/LM Studio/LM Studio.exe"),
                programs("LM Studio/LM Studio.exe"),
                local("LM-Studio/LM Studio.exe"),
            ]),
            models: files(&[
                home(".lmstudio/settings.json").and_then(|f| lm_studio_folder(&f)),
                home(".lmstudio/models"),
                home(".cache/lm-studio/models"),
            ]),
        },
        Runner {
            id: "jan",
            name: "Jan",
            program: first(vec![
                local("Programs/jan/Jan.exe"),
                local("Jan/Jan.exe"),
                programs("Jan/Jan.exe"),
            ]),
            models: files(&[
                app_data("Jan/data/llamacpp/models"),
                app_data("Jan/data/models"),
            ]),
        },
        Runner {
            id: "gpt4all",
            name: "GPT4All",
            program: first(vec![
                home("gpt4all/bin/chat.exe"),
                programs("gpt4all/bin/chat.exe"),
                local("Programs/gpt4all/bin/chat.exe"),
            ]),
            models: files(&[local("nomic.ai/GPT4All")]),
        },
        Runner {
            id: "koboldcpp",
            name: "KoboldCpp",
            // One file without an installer: known only from `PATH`.
            program: places.in_path("koboldcpp.exe"),
            models: Vec::new(),
        },
        Runner {
            id: CACHE,
            name: "Hugging Face",
            program: None,
            models: files(&[places
                .hub_cache
                .clone()
                .or_else(|| home(".cache/huggingface/hub"))]),
        },
    ];
    all.into_iter()
        .filter(|r| r.program.is_some() || !r.models.is_empty())
        .collect()
}

/// How deep below a model folder files are looked for (the Hugging Face
/// cache: model, `snapshots`, commit, and a folder per quant), and how many
/// entries are looked at in all, so that a folder set by mistake costs
/// little.
const DEPTH: usize = 5;
const ENTRIES: usize = 5000;

/// The GGUF models in the folders; a folder named twice counts once.
fn files(folders: &[Option<PathBuf>]) -> Vec<Kept> {
    let mut found: Vec<Kept> = Vec::new();
    let mut seen: Vec<PathBuf> = Vec::new();
    for folder in folders.iter().flatten() {
        if seen.contains(folder) {
            continue;
        }
        seen.push(folder.clone());
        let mut left = ENTRIES;
        walk(folder, DEPTH, &mut left, &mut |path, size| {
            let Some(name) = path.strip_prefix(folder).ok().and_then(file_name) else {
                return;
            };
            // The parts of a split model, and a model in two snapshots.
            match found.iter_mut().find(|k| k.name == name.model) {
                Some(kept) if name.part > 1 => kept.size += size,
                Some(kept) => kept.size = kept.size.max(size),
                None => found.push(Kept {
                    name: name.model,
                    size,
                }),
            }
        });
    }
    found.sort_by(|a, b| a.name.cmp(&b.name));
    found
}

/// Calls `on` with each `.gguf` file, in the order of their names. Links to
/// files count (Hugging Face's cache is made of them), links to folders are
/// not followed.
fn walk(folder: &Path, depth: usize, left: &mut usize, on: &mut dyn FnMut(&Path, u64)) {
    let Ok(entries) = fs::read_dir(folder) else {
        return;
    };
    let mut entries: Vec<_> = entries.flatten().take(*left).collect();
    *left -= entries.len();
    entries.sort_by_key(fs::DirEntry::file_name);
    for entry in entries {
        let path = entry.path();
        if entry.file_type().is_ok_and(|t| t.is_dir()) {
            if depth > 1 {
                walk(&path, depth - 1, left, on);
            }
        } else if path
            .extension()
            .is_some_and(|e| e.eq_ignore_ascii_case("gguf"))
            && let Ok(meta) = fs::metadata(&path)
            && meta.is_file()
        {
            on(&path, meta.len());
        }
    }
}

struct FileName {
    model: String,
    /// Which part of a split model, from 1.
    part: u32,
}

/// What a model file is called: its publisher, when a folder names one, and
/// its own name. None for the image reader beside a model.
fn file_name(path: &Path) -> Option<FileName> {
    let parts: Vec<&str> = path
        .components()
        .filter_map(|c| match c {
            Component::Normal(name) => name.to_str(),
            _ => None,
        })
        .collect();
    let (file, folders) = parts.split_last()?;
    let mut stem = file.rsplit_once('.').map_or(*file, |(stem, _)| stem);
    if stem.to_ascii_lowercase().contains("mmproj") {
        return None;
    }
    let mut part = 1;
    // `name-00002-of-00003`
    if let Some((rest, _)) = stem.rsplit_once("-of-")
        && let Some((name, number)) = rest.rsplit_once('-')
        && let Ok(number) = number.parse()
    {
        stem = name;
        part = number;
    }
    // Jan calls every file `model` and names its folder.
    if stem.eq_ignore_ascii_case("model") {
        stem = folders.last()?;
    }
    let publisher = folders.first().and_then(|first| {
        // The cache's folders: `models--publisher--model`.
        match first.strip_prefix("models--") {
            Some(rest) => rest.split_once("--").map(|(publisher, _)| publisher),
            None => (folders.len() > 1).then_some(*first),
        }
    });
    Some(FileName {
        model: match publisher {
            Some(publisher) => format!("{publisher}/{stem}"),
            None => stem.to_owned(),
        },
        part,
    })
}

/// The folder the user chose for LM Studio's models.
fn lm_studio_folder(settings: &Path) -> Option<PathBuf> {
    #[derive(Deserialize)]
    #[serde(rename_all = "camelCase")]
    struct Settings {
        downloads_folder: Option<PathBuf>,
    }
    let text = fs::read_to_string(settings).ok()?;
    let settings: Settings = serde_json::from_str(&text).ok()?;
    settings.downloads_folder.filter(|f| f.is_absolute())
}

/// Ollama's models: a manifest each, `manifests/<host>/<user>/<name>/<tag>`,
/// that lists the size of its files.
fn ollama_models(folder: &Path) -> Vec<Kept> {
    #[derive(Deserialize)]
    struct Manifest {
        #[serde(default)]
        layers: Vec<Layer>,
    }
    #[derive(Deserialize)]
    #[serde(rename_all = "camelCase")]
    struct Layer {
        #[serde(default)]
        media_type: String,
        #[serde(default)]
        size: u64,
    }
    fn folders(at: &Path) -> Vec<PathBuf> {
        fs::read_dir(at)
            .into_iter()
            .flatten()
            .flatten()
            .filter(|e| e.file_type().is_ok_and(|t| t.is_dir()))
            .map(|e| e.path())
            .collect()
    }
    fn named(path: &Path) -> &str {
        path.file_name().and_then(|n| n.to_str()).unwrap_or("")
    }
    let mut found = Vec::new();
    for user in folders(&folder.join("manifests"))
        .iter()
        .flat_map(|host| folders(host))
    {
        for model in folders(&user) {
            let tags = fs::read_dir(&model).into_iter().flatten().flatten();
            for tag in tags.map(|t| t.path()) {
                let Some(manifest) = fs::read(&tag)
                    .ok()
                    .and_then(|b| serde_json::from_slice::<Manifest>(&b).ok())
                else {
                    continue;
                };
                // Models of Ollama's cloud have no weights here.
                if !manifest
                    .layers
                    .iter()
                    .any(|l| l.media_type.ends_with("image.model"))
                {
                    continue;
                }
                let base = format!("{}:{}", named(&model), named(&tag));
                found.push(Kept {
                    name: match named(&user) {
                        "library" => base,
                        user => format!("{user}/{base}"),
                    },
                    size: manifest.layers.iter().map(|l| l.size).sum(),
                });
            }
        }
    }
    found.sort_by(|a, b| a.name.cmp(&b.name));
    found
}

#[cfg(test)]
mod tests {
    use super::{CACHE, Kept, Places, find};
    use std::fs;
    use std::path::{Path, PathBuf};

    /// A folder of its own, removed when the test ends.
    struct Folder(PathBuf);

    impl Folder {
        fn new(name: &str) -> Self {
            let folder = std::env::temp_dir().join(format!(
                "haskone-local-runners-{}-{name}",
                std::process::id()
            ));
            let _ = fs::remove_dir_all(&folder);
            fs::create_dir_all(&folder).unwrap();
            Self(folder)
        }

        fn file(&self, path: &str, content: &str) {
            let path = self.0.join(path);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, content).unwrap();
        }

        fn places(&self) -> Places {
            Places {
                home: Some(self.0.join("home")),
                app_data: Some(self.0.join("roaming")),
                local_app_data: Some(self.0.join("local")),
                program_files: Some(self.0.join("programs")),
                ..Places::default()
            }
        }
    }

    impl Drop for Folder {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn kept(name: &str, size: u64) -> Kept {
        Kept {
            name: name.into(),
            size,
        }
    }

    #[test]
    fn a_computer_without_any_has_none() {
        let folder = Folder::new("none");
        assert!(find(&folder.places()).is_empty());
        assert!(find(&Places::default()).is_empty());
    }

    #[test]
    fn ollama_is_found_closed_with_its_models() {
        let folder = Folder::new("ollama");
        folder.file("local/Programs/Ollama/ollama.exe", "");
        folder.file("local/Programs/Ollama/ollama app.exe", "");
        let base = "home/.ollama/models/manifests/registry.ollama.ai";
        let weights = r#"{"layers":[
            {"mediaType":"application/vnd.ollama.image.model","size":1000},
            {"mediaType":"application/vnd.ollama.image.license","size":20}]}"#;
        folder.file(&format!("{base}/library/llama3.2/1b"), weights);
        folder.file(&format!("{base}/contoso/helper/latest"), weights);
        folder.file(&format!("{base}/library/big/cloud"), r#"{"layers":[]}"#);
        folder.file(&format!("{base}/library/broken/latest"), "not json");
        let found = find(&folder.places());
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].id, "ollama");
        assert!(
            found[0]
                .program
                .as_deref()
                .is_some_and(|p| p.ends_with("ollama app.exe"))
        );
        assert_eq!(
            found[0].models,
            [
                kept("contoso/helper:latest", 1020),
                kept("llama3.2:1b", 1020)
            ]
        );

        let moved = Places {
            ollama_models: Some(folder.0.join("elsewhere")),
            ..folder.places()
        };
        assert!(find(&moved)[0].models.is_empty());
    }

    #[test]
    fn lm_studio_models_are_named_by_publisher_and_file() {
        let folder = Folder::new("lmstudio");
        folder.file("local/Programs/LM Studio/LM Studio.exe", "");
        let models = "home/.lmstudio/models/contoso/Tiny-1B-GGUF";
        folder.file(&format!("{models}/Tiny-1B-Q4_K_M.gguf"), "12345");
        folder.file(&format!("{models}/mmproj-Tiny-1B-f16.gguf"), "1");
        folder.file(&format!("{models}/notes.txt"), "1");
        folder.file(
            "chosen/fabrikam/Large/Large-Q8_0-00001-of-00002.gguf",
            "123",
        );
        folder.file("chosen/fabrikam/Large/Large-Q8_0-00002-of-00002.gguf", "45");
        let chosen = serde_json::json!({ "downloadsFolder": folder.0.join("chosen") });
        folder.file("home/.lmstudio/settings.json", &chosen.to_string());
        let found = find(&folder.places());
        assert_eq!(found.len(), 1);
        assert!(found[0].program.is_some());
        assert_eq!(
            found[0].models,
            [
                kept("contoso/Tiny-1B-Q4_K_M", 5),
                kept("fabrikam/Large-Q8_0", 5)
            ]
        );
    }

    #[test]
    fn models_an_app_left_behind_are_found_without_it() {
        let folder = Folder::new("left");
        folder.file(
            "roaming/Jan/data/llamacpp/models/contoso/Tiny-Q4_0/model.gguf",
            "123",
        );
        folder.file("local/nomic.ai/GPT4All/Small.Q4_0.gguf", "12");
        folder.file(
            "home/.cache/huggingface/hub/models--fabrikam--Mini-GGUF/snapshots/abc/Mini-Q4_K_M.gguf",
            "1",
        );
        folder.file(
            "home/.cache/huggingface/hub/models--fabrikam--Other/snapshots/abc/model.safetensors",
            "1",
        );
        let found = find(&folder.places());
        let ids: Vec<_> = found.iter().map(|r| r.id).collect();
        assert_eq!(ids, ["jan", "gpt4all", CACHE]);
        assert!(found.iter().all(|r| r.program.is_none()));
        assert_eq!(found[0].models, [kept("contoso/Tiny-Q4_0", 3)]);
        assert_eq!(found[1].models, [kept("Small.Q4_0", 2)]);
        assert_eq!(found[2].models, [kept("fabrikam/Mini-Q4_K_M", 1)]);
    }

    #[test]
    fn a_program_on_the_path_counts() {
        let folder = Folder::new("path");
        folder.file("tools/koboldcpp.exe", "");
        let places = Places {
            path: vec![Path::new("missing").into(), folder.0.join("tools")],
            ..Places::default()
        };
        let found = find(&places);
        assert_eq!(found.len(), 1);
        assert_eq!((found[0].id, found[0].models.len()), ("koboldcpp", 0));
    }
}
