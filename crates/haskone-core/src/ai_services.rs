//! The AI services programs talk to over the internet, told from a
//! connection's address: haskone asks Windows' own name cache which
//! addresses it last gave for these names (nothing is sent) and compares
//! them with the open connections. A connection made through a proxy, or
//! whose name left the cache, is not recognized; and services behind a
//! shared network can share an address with other sites.

/// A service and one of the names its programs connect to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Service {
    pub host: &'static str,
    pub name: &'static str,
    /// Its logo in the app's brand logos, when there is one.
    pub logo: Option<&'static str>,
}

const fn service(host: &'static str, name: &'static str, logo: Option<&'static str>) -> Service {
    Service { host, name, logo }
}

pub const SERVICES: &[Service] = &[
    service("api.anthropic.com", "Anthropic", Some("anthropic")),
    service("claude.ai", "Anthropic", Some("anthropic")),
    service("api.openai.com", "OpenAI", None),
    service("chatgpt.com", "OpenAI", None),
    service(
        "generativelanguage.googleapis.com",
        "Google Gemini",
        Some("googlegemini"),
    ),
    service(
        "cloudcode-pa.googleapis.com",
        "Google Gemini",
        Some("googlegemini"),
    ),
    service(
        "api.githubcopilot.com",
        "GitHub Copilot",
        Some("githubcopilot"),
    ),
    service(
        "api.individual.githubcopilot.com",
        "GitHub Copilot",
        Some("githubcopilot"),
    ),
    service("api2.cursor.sh", "Cursor", Some("cursor")),
    service("api.mistral.ai", "Mistral AI", Some("mistralai")),
    service("api.deepseek.com", "DeepSeek", Some("deepseek")),
    service("openrouter.ai", "OpenRouter", Some("openrouter")),
    service("api.groq.com", "Groq", None),
    service("api.x.ai", "xAI", None),
    service("api.cohere.com", "Cohere", None),
    service("api.perplexity.ai", "Perplexity", Some("perplexity")),
    service("huggingface.co", "Hugging Face", Some("huggingface")),
    service("router.huggingface.co", "Hugging Face", Some("huggingface")),
];

/// Connections of one program to one service.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Talk {
    pub pid: u32,
    pub service: Service,
    pub connections: usize,
}

/// Which of `connections` (process id and remote address) go to a service
/// whose `addresses` (service and address, as cached) are known.
pub fn talks(connections: &[(u32, String)], addresses: &[(Service, String)]) -> Vec<Talk> {
    let mut found: Vec<Talk> = Vec::new();
    for (pid, remote) in connections {
        let Some((service, _)) = addresses.iter().find(|(_, address)| address == remote) else {
            continue;
        };
        match found
            .iter_mut()
            .find(|t| t.pid == *pid && t.service.name == service.name)
        {
            Some(talk) => talk.connections += 1,
            None => found.push(Talk {
                pid: *pid,
                service: *service,
                connections: 1,
            }),
        }
    }
    found.sort_by(|a, b| (a.pid, a.service.name).cmp(&(b.pid, b.service.name)));
    found
}

#[cfg(test)]
mod tests {
    use super::{SERVICES, talks};

    #[test]
    fn connections_gather_by_program_and_service() {
        let addresses = [
            (SERVICES[0], "192.0.2.10".to_owned()),
            (SERVICES[1], "192.0.2.11".to_owned()),
            (SERVICES[2], "2001:db8::1".to_owned()),
        ];
        let connections = [
            (7, "192.0.2.10".to_owned()),
            (7, "192.0.2.11".to_owned()),
            (7, "198.51.100.1".to_owned()),
            (9, "2001:db8::1".to_owned()),
        ];
        let found = talks(&connections, &addresses);
        assert_eq!(found.len(), 2);
        assert_eq!((found[0].pid, found[0].connections), (7, 2));
        assert_eq!(found[1].service.name, "OpenAI");
        assert!(talks(&connections, &[]).is_empty());
    }
}
