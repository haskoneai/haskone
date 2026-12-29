# AI in haskone

Status: design, 2026-12-19. Planned for phase 2; nothing here is built in phase 1, except that the existing Argus AI bridge stays. Network monitoring, sharing and routing AI across a home or office network are planned in [network-and-ai.md](network-and-ai.md).

## Principles

- **Off until the user turns it on.** No data leaves the machine before the user picks a provider.
- **Local first.** Local models (Ollama, LM Studio, llama.cpp) are the default suggestion; free and paid cloud providers are optional.
- **One protocol for providers.** haskone speaks the OpenAI-compatible chat API (`/v1/chat/completions`), which Ollama, LM Studio, llama.cpp, vLLM, FreeLLMAPI, OpenRouter and most cloud providers offer. Anthropic's API is added as a second adapter.
- **AI suggests, the user approves.** Every action an AI proposes (stop a process, change a configuration file, create a site) shows exactly what will change and runs only after the user confirms. This uses the same confirmation as the diagnosis actions.
- **Use existing coding agents, don't build one.** Coding agents (Claude Code, Codex, OpenCode and others) and the apps that manage them (T3 Code, Orca) are fast-moving products. haskone connects to them rather than competing with them.

## Three parts

The AI work has three parts: the models haskone talks to, the features built on them, and the coding agents it connects to.

### 1. AI providers (models)

| Kind | Examples | Notes |
| --- | --- | --- |
| Local | **Ollama**, LM Studio, llama.cpp server | Free and private. haskone installs and runs llama.cpp as a catalog service, like MySQL, with model downloads from Hugging Face and GPU usage visible in the System part |
| Self-hosted router | **FreeLLMAPI** | One OpenAI-compatible endpoint in front of many free-tier providers. Its README says "personal experimentation only", each provider's own terms still apply, and its Windows build is unsigned. Offered as a "custom endpoint" option, not built in |
| Paid cloud | Anthropic, OpenAI, OpenRouter, Google, Mistral | The user's own API key |

- API keys are stored in the OS credential store (Windows Credential Manager, macOS Keychain, Secret Service on Linux), never in settings files or logs.
- Settings → AI shows, for each provider, where data goes, in the same style as the privacy table in [PRIVACY.md](../../PRIVACY.md).

### 2. Built-in assistant

A side panel for questions about this computer and its dev environment, answered with live data:

- "Why won't MySQL start?": reads the diagnosis findings and the error log, then explains in plain words and proposes the fix.
- "What slowed my PC down at 3 pm?": queries the history store (the Argus AI bridge already exposes it).
- "Set up a Laravel site called shop with PHP 8.3": proposes the steps, runs them after confirmation.
- "Explain this process", "Is this startup item needed?".

The assistant only sees data through the same tools that the MCP server exposes (below), so its access is limited, listed and auditable.

### 3. MCP server for coding agents

Argus already has a **read-only MCP server** over a local pipe, off by default ([crates/argus-app/src/automation/](../../crates/argus-app/src/automation/)). haskone extends it with dev-environment tools so any agent can work with the local stack:

| Tool | Read or change | Purpose |
| --- | --- | --- |
| `list_sites`, `get_site` | Read | URLs, document roots, PHP versions, workers |
| `get_service_status`, `read_service_log` | Read | What's running and why something failed |
| `diagnose` | Read | The diagnosis findings for a service or site |
| `start_service`, `stop_service`, `restart_service` | Change | Needs the user's approval in haskone each time, or a per-agent "always allow" |
| `create_site`, `set_site_php` | Change | Same approval rule |
| `create_database` | Change | Same approval rule |

Read-only tools keep today's model: off by default, local pipe only, same Windows user only. Change tools are a separate switch.

## Vibe-coding agents

| Option | What it is | How haskone works with it |
| --- | --- | --- |
| **Claude Code, Codex, OpenCode, Aider, ...** | Coding agents in a terminal | "Open in agent" on each site opens a terminal in the site's folder with the agent of the user's choice; the agent uses haskone's MCP server |
| **T3 Code** (MIT) | A control plane for coding agents: desktop, web and mobile, one git worktree per thread, agents driven through ACP and MCP | Same "Open in" integration and MCP connection. Its README says forks must use their own branding, so haskone links to it, not embeds it |
| **Orca** (MIT) | A desktop "agent IDE" running CLI agents in worktrees, with bots triggered from Slack, Linear or GitHub | Same "Open in" integration. Its README says it collects anonymous usage telemetry by default |

None of these provides models itself: they run the agents the user has installed and signed in to. Pointing an agent at a local model (for example Ollama) is configured in the agent, and haskone's docs will show how.

A built-in coding agent can be reconsidered later by implementing the Agent Client Protocol (ACP) client, which would let haskone host any ACP agent in its own window. That is a large piece of work and is not planned.

## Order of work (phase 2)

1. Provider settings: Ollama, OpenAI-compatible custom endpoint, Anthropic; keys in the credential store.
2. MCP dev-environment tools, read-only first.
3. "Open in agent" for sites.
4. Assistant panel using the MCP tools.
5. llama.cpp as a catalog service (built 2026-12-24; Ollama stays something users install themselves).
6. MCP change tools with approvals.
