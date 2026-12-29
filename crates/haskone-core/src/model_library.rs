//! Which models to download for this computer: a short list of known good
//! ones with what each is for and its size, a search on Hugging Face, and
//! whether a model fits this computer's memory. The list and the idea of
//! saying what fits before a download come from Portable AI Studio (MIT,
//! docs/project/LICENSES.md). Only names and sizes pass through here;
//! llama.cpp downloads the files (`crate::llamacpp`).

use serde::Deserialize;

/// What a model is good for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Use {
    Chat,
    Code,
    /// Reads images as well as text.
    Vision,
}

/// A model worth suggesting.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Pick {
    /// As llama.cpp downloads it.
    pub name: &'static str,
    /// Bytes to download, the image reader of a `Vision` model included.
    pub size: u64,
    pub good_for: Use,
}

/// The suggestions, the smallest first. Sizes as Hugging Face lists the
/// files (2026-12-25).
pub const PICKS: &[Pick] = &[
    Pick {
        name: "Qwen/Qwen2.5-Coder-0.5B-Instruct-GGUF:Q4_K_M",
        size: 491_400_064,
        good_for: Use::Code,
    },
    Pick {
        name: "bartowski/Llama-3.2-1B-Instruct-GGUF:Q4_K_M",
        size: 807_694_464,
        good_for: Use::Chat,
    },
    Pick {
        name: "bartowski/Llama-3.2-3B-Instruct-GGUF:Q4_K_M",
        size: 2_019_377_696,
        good_for: Use::Chat,
    },
    Pick {
        name: "ggml-org/Qwen2.5-VL-3B-Instruct-GGUF:Q4_K_M",
        size: 2_774_658_784,
        good_for: Use::Vision,
    },
    Pick {
        name: "ggml-org/gemma-3-4b-it-GGUF:Q4_K_M",
        size: 3_341_008_960,
        good_for: Use::Vision,
    },
    Pick {
        name: "bartowski/Qwen2.5-Coder-7B-Instruct-GGUF:Q4_K_M",
        size: 4_683_074_336,
        good_for: Use::Code,
    },
    Pick {
        name: "Qwen/Qwen3-8B-GGUF:Q4_K_M",
        size: 5_027_783_488,
        good_for: Use::Chat,
    },
    Pick {
        name: "ggml-org/gemma-3-12b-it-GGUF:Q4_K_M",
        size: 8_154_775_208,
        good_for: Use::Vision,
    },
    Pick {
        name: "ggml-org/gpt-oss-20b-GGUF",
        size: 12_109_566_624,
        good_for: Use::Chat,
    },
    Pick {
        name: "unsloth/Qwen3-Coder-30B-A3B-Instruct-GGUF:Q4_K_M",
        size: 18_556_689_568,
        good_for: Use::Code,
    },
];

/// Whether `installed`, as llama.cpp lists it, is the model `name`, also
/// when `name` leaves the quant to the server.
pub fn same(installed: &str, name: &str) -> bool {
    let (repo, quant) = name.split_once(':').unwrap_or((name, ""));
    let (have, have_quant) = installed.split_once(':').unwrap_or((installed, ""));
    have.eq_ignore_ascii_case(repo) && (quant.is_empty() || have_quant.eq_ignore_ascii_case(quant))
}

/// Where a model would run on a computer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Fit {
    /// Whole in the graphics card's memory: fast.
    Graphics,
    /// In the computer's memory, on the processor or shared graphics:
    /// slower.
    Memory,
    TooLarge,
}

/// Besides its file a model needs room for the conversation and buffers.
fn needed(size: u64) -> u64 {
    size + size / 10 + (1 << 29)
}

/// Where a model of `size` bytes would run with `graphics` bytes of video
/// memory and `memory` bytes of system memory. Windows and other programs
/// keep a tenth of the first and a quarter of the second. None when the
/// size or the memory is not known.
pub fn fit(size: u64, graphics: u64, memory: u64) -> Option<Fit> {
    if size == 0 || memory == 0 {
        return None;
    }
    let needed = needed(size);
    Some(if needed <= graphics - graphics / 10 {
        Fit::Graphics
    } else if needed <= memory - memory / 4 {
        Fit::Memory
    } else {
        Fit::TooLarge
    })
}

/// A search result.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Found {
    /// `user/repo`; llama.cpp picks the quant (Q4_K_M when there is one).
    pub name: String,
    /// About how large the Q4_K_M file is, from the parameters it says it
    /// has; 0 when it does not say.
    pub size: u64,
    pub downloads: u64,
}

/// The longest search sent.
const MAX_QUERY: usize = 100;

/// The address that searches Hugging Face for GGUF models anyone can
/// download, the most downloaded first; none for an empty search.
pub fn search_url(typed: &str) -> Option<String> {
    // A pasted name or address is searched for by its words.
    let typed = typed
        .trim()
        .trim_start_matches("https://huggingface.co/")
        .trim_end_matches('/');
    let words: String = typed.chars().take(MAX_QUERY).collect();
    let words = words.split(':').next().unwrap_or_default().trim();
    if words.is_empty() {
        return None;
    }
    let mut query = String::new();
    for byte in words.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.') {
            query.push(char::from(byte));
        } else {
            query.push_str(&format!("%{byte:02X}"));
        }
    }
    Some(format!(
        "https://huggingface.co/api/models?search={query}&filter=gguf&gated=false&sort=downloads&limit=20&expand%5B%5D=gguf&expand%5B%5D=downloads&expand%5B%5D=gated"
    ))
}

/// The models in Hugging Face's answer; none when it is not one.
pub fn parse_search(body: &[u8]) -> Option<Vec<Found>> {
    #[derive(Deserialize)]
    struct Entry {
        id: String,
        #[serde(default)]
        downloads: u64,
        /// `false`, or how access is given.
        #[serde(default)]
        gated: serde_json::Value,
        #[serde(default)]
        gguf: Option<Gguf>,
    }
    #[derive(Deserialize)]
    struct Gguf {
        #[serde(default)]
        total: u64,
    }
    let entries: Vec<Entry> = serde_json::from_slice(body).ok()?;
    Some(
        entries
            .into_iter()
            .filter(|e| {
                matches!(
                    e.gated,
                    serde_json::Value::Null | serde_json::Value::Bool(false)
                )
            })
            // The id goes back into a request: only what a name may hold.
            .filter_map(|e| {
                Some(Found {
                    name: crate::llamacpp::model_name(&e.id)?,
                    size: about(e.gguf.map_or(0, |g| g.total)),
                    downloads: e.downloads,
                })
            })
            .collect(),
    )
}

/// The Q4_K_M file of a model with `parameters`: close to 0.62 bytes each
/// (4.68 GB for Qwen2.5 7B's 7.6 billion).
fn about(parameters: u64) -> u64 {
    parameters / 100 * 62
}

#[cfg(test)]
mod tests {
    use super::{Fit, PICKS, about, fit, parse_search, same, search_url};
    use crate::llamacpp::model_name;

    const GB: u64 = 1 << 30;

    #[test]
    fn every_suggestion_can_be_downloaded_and_they_grow() {
        for pick in PICKS {
            assert_eq!(model_name(pick.name).as_deref(), Some(pick.name));
        }
        assert!(PICKS.windows(2).all(|two| two[0].size < two[1].size));
    }

    #[test]
    fn a_model_runs_where_it_fits() {
        // 4.7 GB on an 8 GB card, on a 4 GB card, and with 8 GB in all.
        let size = 4_683_074_336;
        assert_eq!(fit(size, 8 * GB, 32 * GB), Some(Fit::Graphics));
        assert_eq!(fit(size, 4 * GB, 32 * GB), Some(Fit::Memory));
        assert_eq!(fit(size, 0, 6 * GB), Some(Fit::TooLarge));
        assert_eq!(fit(0, 8 * GB, 32 * GB), None);
        assert_eq!(fit(size, 8 * GB, 0), None);
    }

    #[test]
    fn an_installed_model_is_known_with_or_without_its_quant() {
        let have = "ggml-org/gpt-oss-20b-GGUF:MXFP4";
        assert!(same(have, "ggml-org/gpt-oss-20b-GGUF"));
        assert!(!same(have, "ggml-org/gpt-oss-20b-GGUF:Q4_K_M"));
        assert!(!same(have, "ggml-org/gpt-oss-120b-GGUF"));
    }

    #[test]
    fn a_search_is_escaped_and_never_empty() {
        let url = search_url(" qwen coder&limit=9 ").unwrap();
        assert!(url.contains("search=qwen%20coder%26limit%3D9&"));
        let pasted = search_url("https://huggingface.co/u/repo-GGUF:Q8_0").unwrap();
        assert!(pasted.contains("search=u%2Frepo-GGUF&"));
        assert_eq!(search_url("  "), None);
        assert!(search_url(&"é".repeat(500)).is_some());
    }

    #[test]
    fn results_are_open_models_with_names_that_are_safe_to_send() {
        let body = br#"[
            {"id":"u/a-GGUF","downloads":12,"gated":false,"gguf":{"total":7615616512}},
            {"id":"u/asks-first","gated":"manual"},
            {"id":"u/b\"x","gated":false},
            {"id":"u/c-GGUF"}
        ]"#;
        let found = parse_search(body).unwrap();
        let names: Vec<_> = found.iter().map(|f| f.name.as_str()).collect();
        assert_eq!(names, ["u/a-GGUF", "u/c-GGUF"]);
        assert_eq!(found[0].downloads, 12);
        assert_eq!(found[1].size, 0);
        assert!(parse_search(b"<html>").is_none());
        let real = 4_683_074_336_f64;
        assert!((about(7_615_616_512) as f64 / real - 1.).abs() < 0.05);
    }
}
