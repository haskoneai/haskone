//! The logos of the AI models, their makers and the services that run them:
//! single colour marks (`resources/logos/`, sources and terms in its
//! README.md). The app draws them as tinted icons and the web dashboard as
//! inline pictures, each in its brand's colour.

/// A logo: its name, its SVG file and its brand colour.
pub type Logo = (&'static str, &'static str, u32);

macro_rules! logos {
    ($($name:literal => $color:literal,)*) => {
        pub const LOGOS: &[Logo] = &[
            $(($name, include_str!(concat!("../../../resources/logos/", $name, ".svg")), $color),)*
        ];
    };
}
logos! {
    "agnes" => 0x000000,
    "anthropic" => 0x191919,
    "bytedance" => 0x3C8CFF,
    "cerebras" => 0xF15A29,
    "claude" => 0xD97757,
    "cloudflare" => 0xF38020,
    "cohere" => 0xFF7759,
    "cursor" => 0x000000,
    "deepseek" => 0x5786FE,
    "fireworks" => 0x5019C5,
    "flux" => 0x000000,
    "github" => 0x181717,
    "githubcopilot" => 0x000000,
    "google" => 0x4285F4,
    "googlegemini" => 0x8E75B2,
    "groq" => 0xF55036,
    "huggingface" => 0xFFD21E,
    "ibm" => 0x0F62FE,
    "kilocode" => 0x000000,
    "kimi" => 0x1783FF,
    "ling" => 0x144DFF,
    "liquid" => 0x000000,
    "lmstudio" => 0x000000,
    "longcat" => 0x29E154,
    "meta" => 0x0467DF,
    "microsoft" => 0x0078D4,
    "minimax" => 0xE73562,
    "mistralai" => 0xFA520F,
    "modelscope" => 0x624AFF,
    "nebius" => 0x000000,
    "nousresearch" => 0x000000,
    "nvidia" => 0x76B900,
    "ollama" => 0x000000,
    "openai" => 0x412991,
    "openrouter" => 0x94A3B8,
    "ovh" => 0x123F6D,
    "perplexity" => 0x1FB8CD,
    "pollinations" => 0x000000,
    "qwen" => 0x6950EF,
    "sambanova" => 0xEE7624,
    "sensenova" => 0x5B2AD8,
    "siliconcloud" => 0x6E29F6,
    "stepfun" => 0x0160FF,
    "tencent" => 0x0055E9,
    "together" => 0xFC4C02,
    "xai" => 0x000000,
    "xiaomi" => 0xFF6900,
    "zai" => 0x2D2D2D,
}

/// Clients and providers by a word in the name they give themselves, the
/// first that fits.
pub const SERVICES: &[(&str, &str)] = &[
    ("claude", "claude"),
    ("anthropic", "anthropic"),
    ("cursor", "cursor"),
    ("copilot", "githubcopilot"),
    ("gemini", "googlegemini"),
    ("google", "google"),
    ("chatgpt", "openai"),
    ("codex", "openai"),
    ("ollama", "ollama"),
    ("lm studio", "lmstudio"),
    ("lmstudio", "lmstudio"),
    ("mistral", "mistralai"),
    ("openrouter", "openrouter"),
    ("hugging", "huggingface"),
    ("deepseek", "deepseek"),
    ("perplexity", "perplexity"),
    ("qwen", "qwen"),
    ("llama", "meta"),
    ("kilo", "kilocode"),
    ("ovh", "ovh"),
    ("groq", "groq"),
    ("cerebras", "cerebras"),
    ("cloudflare", "cloudflare"),
    ("github", "github"),
    ("nvidia", "nvidia"),
    ("zhipu", "zai"),
    ("z.ai", "zai"),
    ("moonshot", "kimi"),
    ("kimi", "kimi"),
    ("cohere", "cohere"),
    ("minimax", "minimax"),
    ("sambanova", "sambanova"),
    ("modelscope", "modelscope"),
    ("together", "together"),
    ("fireworks", "fireworks"),
    ("siliconflow", "siliconcloud"),
    ("nebius", "nebius"),
    ("pollinations", "pollinations"),
    ("longcat", "longcat"),
    ("agnes", "agnes"),
    ("xai", "xai"),
];

/// The logo of an AI client or provider, from the name it gives itself (an
/// MCP client's `clientInfo.name`, a provider's name): none for one without
/// a logo here.
pub fn of_service(name: &str) -> Option<&'static str> {
    let name = name.to_ascii_lowercase();
    // "OpenAI-compatible" names a way to connect, not the company.
    if name.contains("openai") && !name.contains("openai-compatible") {
        return Some("openai");
    }
    SERVICES
        .iter()
        .find(|(word, _)| name.contains(word))
        .map(|(_, logo)| *logo)
}

#[cfg(test)]
mod tests {
    use super::{LOGOS, SERVICES, of_service};

    #[test]
    fn every_logo_named_is_there() {
        let there = |logo: &str| LOGOS.iter().any(|(name, _, _)| *name == logo);
        for (word, logo) in SERVICES {
            assert!(there(logo), "{word}");
        }
        for (start, _, logo) in crate::model_names::FAMILIES {
            assert!(logo.is_none_or(there), "{start}");
        }
        for (name, svg, _) in LOGOS {
            assert!(
                svg.starts_with("<svg") && !svg.contains("<script"),
                "{name}"
            );
        }
    }

    #[test]
    fn services_are_known_by_a_word_of_their_name() {
        assert_eq!(of_service("claude-code"), Some("claude"));
        assert_eq!(of_service("Kilo Gateway (no key needed)"), Some("kilocode"));
        assert_eq!(of_service("OpenAI"), Some("openai"));
        assert_eq!(of_service("Custom (OpenAI-compatible)"), None);
        assert_eq!(of_service("some-client"), None);
    }
}
