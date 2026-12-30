//! What the AI providers charge for, as the app and the web dashboard sort
//! their models. A module of its own, since the dashboard (`freellmapi`) and
//! the router's client (`ai_router`) both need it.

/// Providers that give a free allowance and bill the same key past it.
pub(crate) const FREE_THEN_PAID: &[&str] = &[
    "cerebras",
    "cloudflare",
    "cohere",
    "google",
    "groq",
    "huggingface",
    "meganova",
    "mistral",
    "nutrient",
    "ollama",
    "openrouter",
    "requesty",
    "siliconflow",
    "zhipu",
];
/// Providers that only answer from prepaid credit.
pub(crate) const PAID_ONLY: &[&str] = &["ainative", "opencode", "reka"];
