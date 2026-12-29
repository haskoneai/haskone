//! What went through the AI router: requests and tokens per model over the
//! last seven days, as the router counts them itself (FreeLLMAPI's
//! `/api/analytics`), read through the sign-in it offers on this computer
//! only. Counts only: no prompt or answer is asked for.

use std::time::Duration;

use serde::{Deserialize, Serialize};
use serde_json::Value;

/// A model's use.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModelUse {
    pub model: String,
    /// The provider that served it, as the router names it.
    pub provider: String,
    pub requests: u64,
    pub input_tokens: u64,
    pub output_tokens: u64,
}

/// The models `/api/analytics/by-model` lists, the most used first.
pub fn parse(body: &str) -> Option<Vec<ModelUse>> {
    #[derive(Deserialize)]
    #[serde(rename_all = "camelCase")]
    struct Row {
        model_id: String,
        #[serde(default)]
        endpoint: Option<String>,
        #[serde(default)]
        platform: Option<String>,
        #[serde(default)]
        requests: u64,
        #[serde(default)]
        total_input_tokens: f64,
        #[serde(default)]
        total_output_tokens: f64,
    }
    let rows: Vec<Row> = serde_json::from_str(body).ok()?;
    let mut found: Vec<ModelUse> = rows
        .into_iter()
        .map(|row| ModelUse {
            model: row.model_id,
            provider: row.endpoint.or(row.platform).unwrap_or_default(),
            requests: row.requests,
            input_tokens: row.total_input_tokens.max(0.) as u64,
            output_tokens: row.total_output_tokens.max(0.) as u64,
        })
        .collect();
    found.sort_by(|a, b| b.requests.cmp(&a.requests).then(a.model.cmp(&b.model)));
    Some(found)
}

/// Asks the router on `port`; none when it does not answer or refuses.
pub fn week(port: u16) -> Option<Vec<ModelUse>> {
    let answer = crate::ai_connect::with_session(port, |token| {
        crate::ai::send(
            port,
            "GET",
            "/api/analytics/by-model?range=7d",
            Some(token),
            None,
        )
    })
    .ok()??;
    (answer.status == 200).then(|| parse(&answer.body))?
}

/// The spans the router reports on.
pub const RANGES: [&str; 5] = ["24h", "7d", "30d", "90d", "all"];

/// One hour or day.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct UsagePoint {
    /// `2026-12-25`, or `2026-12-25T14:00:00` for an hour.
    pub at: String,
    pub requests: u64,
    pub failed: u64,
    pub tokens: u64,
}

/// What a provider, an app or a model was used for.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct UsageShare {
    pub name: String,
    /// The provider of a model.
    pub provider: String,
    pub requests: u64,
    pub success_rate: f64,
    pub latency_ms: f64,
    pub input_tokens: u64,
    pub output_tokens: u64,
}

/// What went through the router over a span.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct UsageReport {
    pub range: String,
    pub requests: u64,
    pub success_rate: f64,
    pub input_tokens: u64,
    pub output_tokens: u64,
    pub latency_ms: f64,
    /// Slower than this for one request in twenty.
    pub slow_ms: Option<f64>,
    pub first_word_ms: Option<f64>,
    /// What it would have cost at paid prices, in US dollars, as the router
    /// estimates it.
    pub saved: f64,
    pub timeline: Vec<UsagePoint>,
    pub providers: Vec<UsageShare>,
    pub apps: Vec<UsageShare>,
    pub models: Vec<UsageShare>,
}

fn whole(value: &Value) -> u64 {
    value.as_f64().unwrap_or(0.).max(0.) as u64
}

/// `/api/analytics/by-…`: the most used first.
fn shares(value: &Value, names: &[&str]) -> Vec<UsageShare> {
    let text = |row: &Value, names: &[&str]| {
        names
            .iter()
            .find_map(|name| row[*name].as_str().filter(|s| !s.is_empty()))
            .unwrap_or_default()
            .to_owned()
    };
    let mut found: Vec<UsageShare> = value
        .as_array()
        .into_iter()
        .flatten()
        .map(|row| UsageShare {
            name: text(row, names),
            provider: text(row, &["endpoint", "platform"]),
            requests: whole(&row["requests"]),
            success_rate: row["successRate"].as_f64().unwrap_or(0.),
            latency_ms: row["avgLatencyMs"].as_f64().unwrap_or(0.),
            input_tokens: whole(&row["totalInputTokens"]),
            output_tokens: whole(&row["totalOutputTokens"]),
        })
        .collect();
    found.sort_by(|a, b| b.requests.cmp(&a.requests).then(a.name.cmp(&b.name)));
    found
}

fn timeline(value: &Value) -> Vec<UsagePoint> {
    value
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|row| {
            Some(UsagePoint {
                at: row["timestamp"].as_str()?.to_owned(),
                requests: whole(&row["requests"]),
                failed: whole(&row["failureCount"]),
                tokens: whole(&row["inputTokens"]) + whole(&row["outputTokens"]),
            })
        })
        .collect()
}

/// The report over `range`, one of [`RANGES`]. `offset` is the local
/// time's distance from UTC in minutes, for the days.
pub fn report(port: u16, range: &str, offset: i32) -> Option<UsageReport> {
    let range = RANGES.into_iter().find(|r| *r == range)?;
    crate::ai_connect::with_session(port, |token| {
        let read = |name: &str| {
            let path = format!("/api/analytics/{name}?range={range}&tzOffset={offset}");
            let wait = Duration::from_secs(10);
            crate::ai::request(port, "GET", &path, Some(token), None, wait, 4 * 1024 * 1024)
                .filter(|answer| answer.status == 200)
                .and_then(|answer| serde_json::from_str::<Value>(&answer.body).ok())
        };
        let sum = read("summary")?;
        let list = |name: &str| read(name).unwrap_or_default();
        Some(UsageReport {
            range: range.to_owned(),
            requests: whole(&sum["totalRequests"]),
            success_rate: sum["successRate"].as_f64().unwrap_or(0.),
            input_tokens: whole(&sum["totalInputTokens"]),
            output_tokens: whole(&sum["totalOutputTokens"]),
            latency_ms: sum["avgLatencyMs"].as_f64().unwrap_or(0.),
            slow_ms: sum["p95LatencyMs"].as_f64(),
            first_word_ms: sum["avgTtfbMs"].as_f64(),
            saved: sum["estimatedCostSavings"].as_f64().unwrap_or(0.),
            timeline: timeline(&list("timeline")),
            providers: shares(&list("by-platform"), &["endpoint", "platform"]),
            apps: shares(&list("by-client"), &["clientAgent"]),
            models: shares(&list("by-model"), &["displayName", "modelId"]),
        })
    })
    .ok()?
}

#[cfg(test)]
mod tests {
    use super::{parse, shares, timeline};
    use serde_json::json;

    #[test]
    fn the_report_reads_what_the_router_counts() {
        let rows = json!([
            {"clientAgent": "unknown", "requests": 2, "successRate": 50.0, "avgLatencyMs": 900},
            {"clientAgent": "claude-code", "requests": 9, "successRate": 100, "avgLatencyMs": 400,
             "totalInputTokens": 1000, "totalOutputTokens": 50, "lastSeenAt": null}
        ]);
        let apps = shares(&rows, &["clientAgent"]);
        assert_eq!(apps[0].name, "claude-code");
        assert_eq!(apps[0].input_tokens, 1000);
        let points = timeline(&json!([
            {"timestamp": "2026-12-24", "requests": 11, "failureCount": 1, "inputTokens": 5, "outputTokens": 6},
            {"requests": 1}
        ]));
        assert_eq!(points.len(), 1);
        assert_eq!((points[0].failed, points[0].tokens), (1, 11));
        assert!(timeline(&json!({})).is_empty());
    }

    #[test]
    fn models_are_listed_by_use() {
        let body = r#"[
            {"platform":"groq","endpoint":"Groq","modelId":"llama-3.3-70b","requests":3,"totalInputTokens":1200,"totalOutputTokens":300,"successRate":100},
            {"platform":"custom","modelId":"local","requests":9,"totalInputTokens":50,"totalOutputTokens":0}
        ]"#;
        let found = parse(body).unwrap();
        assert_eq!(found[0].model, "local");
        assert_eq!(found[0].provider, "custom");
        assert_eq!(found[1].provider, "Groq");
        assert_eq!(found[1].input_tokens, 1200);
        assert_eq!(parse("[]"), Some(Vec::new()));
        assert_eq!(parse("{}"), None);
    }
}
