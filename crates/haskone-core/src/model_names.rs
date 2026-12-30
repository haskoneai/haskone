//! Friendly names for AI models, and who makes them: `bartowski/Llama-3.2-
//! 1B-Instruct-GGUF:Q4_K_M` reads as "Llama 3.2 1B Instruct" by Meta,
//! published by bartowski in the Q4_K_M quantization; `claude-sonnet-4-5`
//! is Anthropic's. Makers carry the id of their logo in the app's brand
//! logos (Simple Icons), when there is one. Brand names are not translated.

/// A model's name taken apart for display.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Friendly {
    /// "Llama 3.2 1B Instruct".
    pub title: String,
    /// The company or project behind the model family, when known.
    pub maker: Option<&'static str>,
    /// The logo id of the maker (or of where the file came from).
    pub logo: Option<&'static str>,
    /// Who published the file on Hugging Face (`bartowski`).
    pub publisher: Option<String>,
    /// The quantization (`Q4_K_M`).
    pub quant: Option<String>,
}

/// Model families by the start of a word in the name: maker and logo.
pub const FAMILIES: &[(&str, &str, Option<&str>)] = &[
    ("llama", "Meta", Some("meta")),
    ("codellama", "Meta", Some("meta")),
    ("qwen", "Qwen", Some("qwen")),
    ("qwq", "Qwen", Some("qwen")),
    ("mistral", "Mistral AI", Some("mistralai")),
    ("mixtral", "Mistral AI", Some("mistralai")),
    ("ministral", "Mistral AI", Some("mistralai")),
    ("codestral", "Mistral AI", Some("mistralai")),
    ("devstral", "Mistral AI", Some("mistralai")),
    ("magistral", "Mistral AI", Some("mistralai")),
    ("deepseek", "DeepSeek", Some("deepseek")),
    ("gemini", "Google", Some("googlegemini")),
    ("gemma", "Google", Some("google")),
    ("claude", "Anthropic", Some("claude")),
    ("gpt", "OpenAI", Some("openai")),
    ("o1", "OpenAI", Some("openai")),
    ("o3", "OpenAI", Some("openai")),
    ("o4", "OpenAI", Some("openai")),
    ("whisper", "OpenAI", Some("openai")),
    ("phi", "Microsoft", Some("microsoft")),
    ("granite", "IBM", Some("ibm")),
    ("smollm", "Hugging Face", Some("huggingface")),
    ("sonar", "Perplexity", Some("perplexity")),
    ("grok", "xAI", Some("xai")),
    ("command", "Cohere", Some("cohere")),
    ("aya", "Cohere", Some("cohere")),
    ("glm", "Z.ai", Some("zai")),
    ("kimi", "Moonshot AI", Some("kimi")),
    ("nemotron", "NVIDIA", Some("nvidia")),
    ("hunyuan", "Tencent", Some("tencent")),
    ("minimax", "MiniMax", Some("minimax")),
    ("doubao", "ByteDance", Some("bytedance")),
    ("dola", "ByteDance", Some("bytedance")),
    ("seed", "ByteDance", Some("bytedance")),
    ("mimo", "Xiaomi", Some("xiaomi")),
    ("step", "StepFun", Some("stepfun")),
    ("laguna", "Poolside", None),
    ("lfm", "Liquid AI", Some("liquid")),
    ("sensenova", "SenseTime", Some("sensenova")),
    ("hermes", "Nous Research", Some("nousresearch")),
    ("longcat", "Meituan", Some("longcat")),
    ("ling", "Ant Group", Some("ling")),
    ("agnes", "Agnes AI", Some("agnes")),
    ("voxtral", "Mistral AI", Some("mistralai")),
    ("imagen", "Google", Some("google")),
    ("flux", "Black Forest Labs", Some("flux")),
    ("muse", "Meta", Some("meta")),
];

/// The family a word starts, when it is a known one: `qwen2.5` is Qwen's,
/// `o3-mini` OpenAI's; `phone` is no one's.
fn family(word: &str) -> Option<(&'static str, Option<&'static str>)> {
    let word = word.to_ascii_lowercase();
    FAMILIES.iter().find_map(|(start, maker, logo)| {
        let rest = word.strip_prefix(start)?;
        // Short names must end there or go on with a version.
        let fits = rest.is_empty()
            || rest.starts_with(|c: char| c.is_ascii_digit() || c == '.')
            || start.len() > 4;
        fits.then_some((*maker, *logo))
    })
}

/// How makers write a word of their ids that plain capitals do not give.
const SPELLED: &[(&str, &str)] = &[
    ("gpt", "GPT"),
    ("glm", "GLM"),
    ("oss", "oss"),
    ("deepseek", "DeepSeek"),
    ("codellama", "Code Llama"),
    ("qwq", "QwQ"),
    ("smollm", "SmolLM"),
    ("lfm", "LFM"),
    ("minimax", "MiniMax"),
    ("mimo", "MiMo"),
    ("longcat", "LongCat"),
    ("sensenova", "SenseNova"),
];

/// A word of a known family's id as its maker writes it: `sonnet` is
/// "Sonnet" and `20b` "20B". Words that carry capitals stay.
fn spelled(word: &str) -> String {
    if let Some((_, right)) = SPELLED.iter().find(|(id, _)| *id == word) {
        return (*right).to_owned();
    }
    let size = word
        .strip_suffix('b')
        .is_some_and(|n| !n.is_empty() && n.chars().all(|c| c.is_ascii_digit() || c == '.'));
    if size {
        return word.to_ascii_uppercase();
    }
    let mut chars = word.chars();
    match chars.next() {
        Some(first) if word.len() > 2 && word.chars().all(|c| !c.is_ascii_uppercase()) => {
            format!("{}{}", first.to_ascii_uppercase(), chars.as_str())
        }
        _ => word.to_owned(),
    }
}

/// The words of a known family's id as its name: `claude-sonnet-4-5-20250929`
/// is "Claude Sonnet 4.5", `gpt-4o-mini` "GPT-4o Mini". A release date is
/// left out.
fn titled(words: &[&str]) -> String {
    let digit = |word: &str| word.len() == 1 && word.chars().all(|c| c.is_ascii_digit());
    let mut title = String::new();
    let mut before = "";
    for word in words {
        if word.len() == 8 && word.chars().all(|c| c.is_ascii_digit()) {
            continue;
        }
        if !title.is_empty() {
            title.push(if digit(before) && digit(word) {
                '.'
            } else if before.eq_ignore_ascii_case("gpt") {
                '-'
            } else {
                ' '
            });
        }
        title.push_str(&spelled(word));
        before = word;
    }
    title
}

/// Whether `word` names a quantization: `Q4_K_M`, `IQ3_XS`, `F16`.
fn is_quant(word: &str) -> bool {
    let word = word.to_ascii_uppercase();
    let word = word.strip_prefix('I').unwrap_or(&word);
    word.strip_prefix('Q')
        .is_some_and(|rest| rest.starts_with(|c: char| c.is_ascii_digit()))
        || matches!(word, "F16" | "BF16" | "F32" | "MXFP4")
}

/// The logo of the family `model` is from: none when it is not a known one,
/// wherever it is offered.
pub fn family_logo(model: &str) -> Option<&'static str> {
    let known = friendly(model);
    known.maker.and(known.logo)
}

/// Takes `name` apart: a Hugging Face `user/repo[:quant]`, Ollama's
/// `llama3.2:1b`, or a plain id such as `gpt-4o-mini` or
/// `claude-sonnet-4-5`.
pub fn friendly(name: &str) -> Friendly {
    // Ollama's tags are more of the name: the size, the kind, the quant.
    if let Some((base, tag)) = name.rsplit_once(':') {
        if tag == "latest" {
            return friendly(base);
        }
        if !base.contains('/') {
            return friendly(&format!("{base}-{tag}"));
        }
    }
    let (path, quant) = match name.rsplit_once(':') {
        Some((path, quant)) if !quant.is_empty() && !quant.contains('/') => {
            (path, Some(quant.to_owned()))
        }
        _ => (name, None),
    };
    let (publisher, repo) = match path.rsplit_once('/') {
        Some((user, repo)) => (Some(user.to_owned()), repo),
        None => (None, path),
    };
    let mut base = repo;
    for suffix in ["-GGUF", "_GGUF", "-gguf", ".gguf", "-Gguf"] {
        if let Some(stripped) = base.strip_suffix(suffix) {
            base = stripped;
        }
    }
    // A file's own name ends in its quant: `qwen2.5-0.5b-instruct-q4_k_m`.
    let quant = quant.or_else(|| {
        let (rest, last) = base.rsplit_once(['-', '.'])?;
        is_quant(last).then(|| {
            base = rest;
            last.to_ascii_uppercase()
        })
    });
    let words: Vec<&str> = base
        .split(['-', '_', ' '])
        .filter(|w| !w.is_empty())
        .collect();
    // "Claude Distill" names the model whose answers it learned from, not its maker.
    let learned_from = |i: usize| {
        words
            .get(i + 1)
            .is_some_and(|next| next.to_ascii_lowercase().starts_with("distill"))
    };
    let found = words
        .iter()
        .enumerate()
        .filter(|(i, _)| !learned_from(*i))
        .find_map(|(_, w)| family(w));
    let title = if words.is_empty() {
        name.to_owned()
    } else if found.is_some() {
        titled(&words)
    } else {
        words.join(" ")
    };
    let from_hub = publisher.is_some() || quant.is_some();
    Friendly {
        title,
        maker: found.map(|(maker, _)| maker),
        logo: found
            .and_then(|(_, logo)| logo)
            .or(from_hub.then_some("huggingface")),
        publisher,
        quant,
    }
}

#[cfg(test)]
mod tests {
    use super::{family_logo, friendly};

    #[test]
    fn hugging_face_names_read_as_the_model() {
        let f = friendly("bartowski/Llama-3.2-1B-Instruct-GGUF:Q4_K_M");
        assert_eq!(f.title, "Llama 3.2 1B Instruct");
        assert_eq!(f.maker, Some("Meta"));
        assert_eq!(f.logo, Some("meta"));
        assert_eq!(f.publisher.as_deref(), Some("bartowski"));
        assert_eq!(f.quant.as_deref(), Some("Q4_K_M"));
        let q = friendly("bartowski/Qwen2.5-Coder-7B-Instruct-GGUF:Q4_K_M");
        assert_eq!(q.title, "Qwen2.5 Coder 7B Instruct");
        assert_eq!(q.logo, Some("qwen"));
    }

    #[test]
    fn a_files_own_name_reads_the_same() {
        let f = friendly("qwen2.5-coder-0.5b-instruct-q4_k_m");
        assert_eq!(f.title, "Qwen2.5 Coder 0.5B Instruct");
        assert_eq!(f.quant.as_deref(), Some("Q4_K_M"));
        assert_eq!((f.maker, f.publisher), (Some("Qwen"), None));
        assert_eq!(friendly("qwen-q").quant, None);
    }

    #[test]
    fn ollama_tags_are_part_of_the_name() {
        let f = friendly("llama3.2:1b");
        assert_eq!((f.maker, f.quant), (Some("Meta"), None));
        assert!(f.title.ends_with("3.2 1B"));
        let q = friendly("qwen3:8b-q4_K_M");
        assert_eq!(q.quant.as_deref(), Some("Q4_K_M"));
        let own = friendly("contoso/helper:latest");
        assert_eq!(own.quant, None);
        assert_eq!(own.publisher.as_deref(), Some("contoso"));
    }

    #[test]
    fn unknown_models_show_where_the_file_came_from() {
        let g = friendly("ggml-org/phi-4-GGUF");
        assert_eq!(g.maker, Some("Microsoft"));
        assert_eq!(g.logo, Some("microsoft"));
        assert_eq!(g.quant, None);
        let unknown = friendly("someone/tiny-model-GGUF:Q8_0");
        assert_eq!(unknown.maker, None);
        assert_eq!(unknown.logo, Some("huggingface"));
    }

    #[test]
    fn known_families_are_written_as_their_makers_write_them() {
        for (id, title) in [
            ("claude-sonnet-4-5", "Claude Sonnet 4.5"),
            ("claude-opus-4-1-20250805", "Claude Opus 4.1"),
            ("claude-opus-4", "Claude Opus 4"),
            ("gpt-4o-mini", "GPT-4o Mini"),
            ("openai/gpt-oss-20b", "GPT-oss 20B"),
            ("gemini-2.5-flash", "Gemini 2.5 Flash"),
            ("ggml-org/gemma-3-4b-it-GGUF", "Gemma 3 4B it"),
            ("deepseek-chat", "DeepSeek Chat"),
            ("o3-mini", "o3 Mini"),
        ] {
            assert_eq!(friendly(id).title, title, "{id}");
        }
    }

    #[test]
    fn cloud_ids_name_their_maker() {
        assert_eq!(friendly("claude-sonnet-4-5").maker, Some("Anthropic"));
        assert_eq!(friendly("gpt-4o-mini").maker, Some("OpenAI"));
        assert_eq!(friendly("o3-mini").maker, Some("OpenAI"));
        assert_eq!(friendly("gemini-2.5-pro").logo, Some("googlegemini"));
        assert_eq!(friendly("deepseek-chat").logo, Some("deepseek"));
        // A plain id from no known family has no logo.
        let local = friendly("local");
        assert_eq!((local.maker, local.logo), (None, None));
        assert_eq!(local.title, "local");
        // Nor has one that learned from a known family's answers.
        assert_eq!(friendly("orbit-3-coder-claude-distill").maker, None);
        assert_eq!(
            friendly("deepseek-r1-distill-qwen-32b").logo,
            Some("deepseek")
        );
        // A service's name before the slash is not the model's maker.
        assert_eq!(family_logo("kilo-auto/free"), None);
        assert_eq!(
            family_logo("nvidia/nemotron-3.5-lightning:free"),
            Some("nvidia")
        );
        assert_eq!(family_logo("stealth/glyph-cluster"), None);
        assert_eq!(friendly("lingual-1").maker, None);
        // Words that only start like a short family name do not count.
        assert_eq!(friendly("photon-1").maker, None);
        assert_eq!(friendly("openai/gpt-oss-20b").maker, Some("OpenAI"));
    }
}
