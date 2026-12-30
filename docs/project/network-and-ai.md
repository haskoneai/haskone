# Phase 2: network monitoring, sharing and AI routing

Status: plan, updated 2026-12-25. This page extends the [AI plan](ai-plan.md) and the [roadmap](haskone-roadmap.md) with three abilities for homes, families and small businesses.

**Built:** haskone AI, one address on this PC for local, free and paid models, with llama.cpp as the local engine ([dev-stack.md](dev-stack.md)). It answers on `127.0.0.1` only.

**Built 2026-12-26:** the Devices page (step 2) and AI sharing (part of step 4): the gateway `haskone_core::share` on port 31416 with sharing keys that have daily request and token limits and an end date, the Routing page in the dashboard, and a guest page for other devices. The owner agreed to the firewall rule (private networks, `haskone-dev` only, its port), which is added through the UAC prompt when sharing is first turned on. HTTPS, mDNS and sharing the dev sites are still open.

**Next:** HTTPS for the PC's name, a `.local` name, and the same check for shared dev sites.

**Planned 2026-12-28:** the [Board](board.md), one list where agents, people with a sharing key and devices post questions and news for the owner. It builds on the sharing keys and the Devices page.

Portable AI Studio, which the first version of this plan gave the gateway, was removed on 2026-12-25: haskone AI does that work.

The three abilities:

1. **Network monitoring:** which devices are on the local network, whether the internet works, and what uses it.
2. **Sharing:** the dev stack and local AI served to other devices on the network, safely.
3. **AI routing:** one address on the network for local, free and paid models, with limits per person or device.

## Principles

- **Reuse what exists.** The gateway is haskone AI, which the app already runs and watches. Sharing puts an access check in front of it instead of adding a second gateway.
- **Off until turned on.** Nothing is shared on the network and nothing leaves the house until the owner turns it on. The window shows plainly when a request goes to the internet.
- **Normal rights first.** Everything that works without administrator rights comes first. A firewall rule, a background service that runs without anyone signed in, and a capture driver are each asked of the owner first (see [Consent needed](#consent-needed)).
- **Small hardware.** The target is one ordinary PC in a home or office, not a server rack.

## Who it is for

| User | Wants |
| --- | --- |
| A home | Which devices are on the Wi-Fi, an alert for an unknown one, whether the internet is down or slow, a private assistant that works offline |
| A family | The same, plus roles (owner, adult, child, guest), spending limits on paid models, local models only for children |
| A small business | A shared AI address for staff, with paid models on the company's own keys, usage per person, and the dev stack on the office network for testing |

## Network monitoring

What the app can learn about the local network from one PC, and what needs the router.

### What can be seen, and how

| Ability | Source | Rights |
| --- | --- | --- |
| Devices on the network: IP, MAC, maker, name, first and last seen | The system's neighbour table (`GetIpNetTable2`), with names from mDNS, NetBIOS, SSDP and DHCP host names where devices announce them; the maker from the MAC prefix list | Normal |
| A device that answers but is not in the table yet | A light ping or ARP sweep of the local subnet, limited in rate and on demand | Normal |
| "New device joined" and "device left" | A history of the device list, kept with the existing history files | Normal |
| Internet health: up or down, delay, packet loss, DNS time | Timed checks to the router, a DNS server and a well-known address, every 30 to 60 seconds | Normal |
| Speed test | On request only, against a server the owner picks; never automatic, because it uses data | Normal |
| Which program on this PC uses the network | The Network page Argus already has | Normal |
| Traffic per device for the whole network | The router's own counters: UPnP IGD, SNMP, or the OpenWrt `ubus` interface | The router's support and its password |
| Every packet on the network | A capture driver (Npcap) and a mirrored switch port | A kernel driver; not planned |

One PC sees only its own traffic. Traffic per device for the whole house needs the router, so the page says which router features were found and what each one allows.

### Page

A **Network** section in the existing Network page, or a page of its own, with:

- the device list (icon by kind, name, which the owner can rename, IP, maker, online or offline, first seen), with "mark as known";
- an internet card with delay and loss over the last day, from history;
- alerts as tray notifications: unknown device, internet down for more than a minute, delay many times its usual.

### Privacy

- The device list stays on this PC, in the app's data folder. It is never sent anywhere.
- MAC addresses and names do not go into the diagnostics log, which may be attached to public bug reports.
- Scans are rate limited and run only on the local subnet. A sweep never leaves private address ranges.

## Sharing on the network

Today the dev stack listens on `127.0.0.1` only. Sharing adds:

| Part | Notes |
| --- | --- |
| A "share on the network" switch per service (sites, AI) | Off by default. Turning it on binds to the private network address, not to every interface |
| Pairing | A 6-digit code or QR code. Roles: owner, member, guest. A device can be removed at any time |
| HTTPS | The stack's own authority from M2 issues a certificate for the PC's name and network address. Devices install the authority once, with a QR code |
| A `.local` name | mDNS, so devices can use `haskone.local` instead of an IP |
| Firewall | A rule for the shared ports on **private** networks only. Adding it needs administrator rights, through the existing privileged helper ([consent needed](#consent-needed)) |

Shared sites stay development sites. The page says that they are not meant for the internet, and nothing opens a port on the router.

## AI routing

One address on the network for every model: haskone AI, behind a check of the device that asks.

### What there is and what is missing

| Ability | State |
| --- | --- |
| OpenAI-compatible address for every model, fallback between providers, usage counters | Built, on this PC only |
| Local models through llama.cpp | Built |
| Paid providers of one's own | Built: **Add your own…** on the Keys tab (OpenAI, Anthropic, DeepSeek, xAI or any OpenAI-compatible address); editing them is still in the dashboard |
| Pairing, and a key per device | Built: a sharing key per person or device, made on the Routing page (Shared until 2026-12-30); a link with the key signs a device in |
| Limits per device or person | Built: requests and tokens a day, an end date, turning a key off |
| An address other devices can reach | Built: the gateway on the private network address, after the firewall rule |

The check for devices belongs in haskone, not in the gateway: the gateway's own key opens everything, so it never leaves this PC.

### Kinds of model

| Kind | Examples | Cost | Leaves the house |
| --- | --- | --- | --- |
| Local | llama.cpp, Ollama, LM Studio | Electricity | No |
| On the network | Another PC or a phone running a model | None | No |
| Free tiers | Providers' free API tiers | None, with limits | Yes |
| Paid | The owner's API keys: OpenAI, Anthropic, Gemini, OpenRouter, Mistral and others | Per use | Yes |

### Family and business controls

Built into the check for devices, shown and set in the app:

- roles: owner, adult, child, guest for families; admin and staff for businesses;
- spending caps per person or device per day or month, for paid providers, in money as well as requests;
- **children:** local models only, no web search, and an optional filter prompt the owner can read;
- a usage report per person and device (requests, tokens, estimated cost), never message content;
- an offline switch: local and network models only, for the whole house.

## Consent needed

Each item needs the owner's yes before it is built, under the project's rule on admin and kernel features:

| Item | Why it needs rights |
| --- | --- |
| Firewall rule for shared ports | Changing the firewall needs administrator rights (privileged helper) |
| Running the stack and the gateway without anyone signed in | A Windows service or scheduled task at start-up |
| Packet capture | A kernel driver (Npcap). Not planned; router counters are used instead |

Stopping a Windows service from the diagnosis (IIS and others), noted in M4, is a related decision.

## Order of work

| Step | Content | Size |
| --- | --- | --- |
| 1 | llama.cpp as a managed service: install, start, logs, diagnosis, status (built) | M |
| 2 | Network devices: neighbour table, names, makers, history, alerts; internet health checks | M |
| 3 | AI page: gateway address, models, providers and usage (built); MCP tools from the AI plan. Providers and clients show their logos (`frontend/logos.rs` already holds Ollama, Anthropic and Claude, Gemini, Mistral, OpenRouter, Hugging Face, DeepSeek, Perplexity, Cursor, LM Studio, Meta and Qwen; OpenAI has none in Simple Icons) | M |
| 4 | Sharing: switch, pairing, HTTPS for the PC's name, mDNS, firewall rule (after consent) | L |
| 5 | Router counters: UPnP IGD first, then SNMP and OpenWrt | M |
| 6 | Family and business controls in the check for devices | M |

Steps 1 and 2 need no new rights and use data haskone can already reach, so they come first. This follows the roadmap's ordering rule.

## Risks and open points

- **Provider terms.** Consumer subscriptions (ChatGPT Plus, Claude Pro, Gemini Advanced) have no API and cannot be shared; only API keys can. FreeLLMAPI's README says "personal experimentation only", and each free tier's own terms apply to pooling. Whether one API key may serve a household or staff is for the owner's legal team (see [LICENSES.md](LICENSES.md)).
- **Security.** Anything shared on the network is reachable by every device on it, including guests and smart devices. Pairing is required as soon as sharing is on, and guest Wi-Fi networks should be treated as untrusted.
- **Scanning.** Some networks (offices, hotels) treat sweeps as attacks. Sweeps are on demand, rate limited, and off on networks Windows marks as public.
- **Hardware.** Local models need memory and a GPU or NPU. The AI page shows what this PC can run before a download starts.
