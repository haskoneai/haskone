# haskone roadmap

Status: draft, 2026-12-19. Brings together the phase 1 plan ([phase-1-plan.md](phase-1-plan.md)), the AI plan ([ai-plan.md](ai-plan.md)) and the eight project ideas from the first review of Argus.

## Where things stand (2026-12-26)

**Built:** the Localhost page and the `haskone-dev` command (Apache or Nginx, PHP, MariaDB or MySQL, Node apps, local domains, HTTPS, diagnosis), the Intelligence page (AI activity, hask, models, keys, usage, local AI, tools, System insights), Studio, one brand folder for names, logo and links, and the website in 11 languages. Details: [dev-stack.md](dev-stack.md), [studio.md](studio.md) (the Studio is its own project since 2026-12-27).

### Before a first release

- ~~Make the GitHub repository public~~: `haskoneai/haskone`, public since 2026-12-29. At the first release, set `repository` in `brands/haskone/brand.json` to it. Until then the website leaves out its source, issue and release links.
- ~~Make `contact@hask.one` receive mail~~: done on 2026-12-26 with Cloudflare Email Routing ([website.md](../development/website.md)).
- Create the update signing keys and enter the public keys and feeds in the brand file (maintainer only).
- Choose code signing ([phase-1-plan.md](phase-1-plan.md#12-open-decisions)). Unsigned builds alarm some antivirus programs. Since Argus 0.9.2 the release workflow signs with evsign, a Chinese signing service, and stops without an account key ([signing.md](../development/signing.md)): open an account there, or have the workflow use another service.
- Finish the legal review: [LICENSES.md](LICENSES.md) and the translated privacy texts.
- Compile the installer and try it on a virtual machine.
- The website is live at hask.one since 2026-12-26 ([hosting.md](hosting.md)); correct what [website.md](../development/website.md) lists as open.

**Not tried for real yet:** the `hosts` and `trust` steps from the app, **Set up** on a machine without servers, a port conflict with IIS or XAMPP, pausing AI on a running stack, and downloading a model from the app. The full list is in [dev-stack.md](dev-stack.md#next).

**Versions (decided 2026-12-25):** haskone starts at 0.1.0 with its own changelog in 14 languages; Argus's notes up to 0.9.2 are in `changelog/argus/` ([release.md](../development/release.md#haskones-own-numbers)).

**Decided on 2026-12-25:**

- Portable AI Studio is removed. Its chat models moved to the Local AI tab; images and voices went with it.
- The History page is called Timeline. What it shows is still "history": the recorded data, its settings and its folder.
- Projects are called Builds in the English app, website and docs. Folders, settings keys and commands keep their names, and the other languages keep their word for project ([product.md](product.md#names)).
- The repository starts private and becomes public before the first download is offered. The public contact address is `contact@hask.one`.
- The website's animated face becomes hask in the app, and paid endpoints of one's own can be added in the app.
- Accounts and a marketplace wait until haskone has users and something to sell.
- Speech-to-text (talking to hask) comes first among the later AI features, as an optional download that runs on the PC; then images, then voices.

**Decided on 2026-12-26:**

- The mark is the swept tile with a white h and a wide arch ([branding-and-theming.md](branding-and-theming.md)). It is animated on the About page, on the welcome screen and when the pointer is on the title-bar logo: bars rise like a chart, join into the h and become hask's face. Its colours follow the time of day.
- A one-button theme switch sits in the page bar; the website's GitHub link moved to the footer, and its Questions section is called FAQ.
- Services, Startup and Connections get count cards above their lists, like the overview band on Processes.

**Next, in this order (set 2026-12-26):**

1. Settings and Components search in the title bar, like the other pages.
2. A Home page: a greeting by time of day, the weather, short reports on the PC and the stack, and hask.
3. The Devices page: devices on the local network ([network-and-ai.md](network-and-ai.md), step 2). The neighbour table reader is in `argus-core` (`neighbours.rs`).
4. A website for several products (the haskone app, hask, more later). Each product has its own licence and an optional repository, since later products need not be open source.

**Next for hask, in this order (set 2027-01-01):**

The ideas come from a look at [LibreChat](https://github.com/LibreChat-AI/LibreChat), a self-hosted chat app for teams. None of its code is used: it needs Docker and several databases, and haskone stays one installer. Each step covers both places hask runs, the app's hask page and the dashboard, which share the saved chats.

1. ~~**Search saved chats**~~ (built 2027-01-01): a search box above the chat list finds words in titles and messages and opens the chat at the match. The search runs on this computer.
2. ~~**Attach files and images**~~ (built 2027-01-02): text files and PDFs as text, images only for models that can see them. Before sending, the page says that an attachment goes to the provider of the model that answers. PDFs are read in a separate process, `haskone-dev pdf-text`. Left for later: the page that other devices open, and scanned PDFs (they need text recognition).
3. ~~**Export and import chats**~~ (built 2027-01-02): one chat or all of them as Markdown or JSON; haskone's own JSON and ChatGPT's export come in (`haskone_core::chat_files`). Left for later: the pictures in ChatGPT's export, and the original dates, which the router's interface cannot set.
4. ~~**Branch a conversation**~~ (built 2027-01-02): **Continue in a copy** under every answer makes a new chat up to there and keeps the original. The chats have no link to each other.
5. **Web search and MCP tools:** off until the user turns them on. Each tool asks before its first use, and answers show their sources.
6. **Answers that survive a lost connection:** a phone that drops off the network gets the rest of the answer when it is back.

Beside these:

- A short guide for using LibreChat and similar chat apps with haskone AI's address, once it has been tried.
- LibreChat's accounts and spending limits as a reference for the family and business controls.

### Waiting for a decision

- Publishing Studio, so that **Get Studio** has something to download: a public repository, its first release, and `studio/latest.json` on the website.
- A full IDE edition with extensions from Open VSX, starting with a haskone extension for existing editors ([studio-ide-plan.md](studio-ide-plan.md)).

## Modules

haskone is one app made of modules that share the same data, window, tray, settings and updater. Each project idea joins the module it strengthens, rather than becoming a separate app.

| Module | What it does | Built from |
| --- | --- | --- |
| **System** | Processes, performance, history, services, startup items, connections, sensors | Argus, as is |
| **Dev** | Local servers, `.test` sites with HTTPS, versions, workers, Laragon import, diagnosis | Phase 1 plan |
| **Insight** | Explains slowdowns and failures, in plain words, from history and diagnosis | Ideas 2 and 3, AI plan |
| **Dashboards** | Arrangeable live widgets, mini overlay, gaming overlay | Idea 1 |
| **Clean** | Startup and bloat scoring, developer-artifact cleanup, uninstall leftovers | Idea 7, Mole's ideas |
| **Guard** | Behaviour-based security monitoring and exposure checks | Idea 4 |
| **Health** | Disk wear and hardware lifespan tracking | Idea 6 |
| **Bench** | Before/after comparisons of system and site performance | Idea 8 |
| **Fleet** | Several machines in one web dashboard | Idea 5 |

## How each idea fits

Each idea below, with the module it belongs to and how it builds on what Argus already has.

### 1. Fluid live dashboard → Dashboards module

- Argus already has desktop and taskbar monitors (the Components page). Dashboards generalize them: a widget grid the user arranges, saved layouts, and an always-on-top mini overlay.
- **Dev widgets** make it haskone's own: requests per site, PHP and MySQL memory, slow queries, worker status, next to CPU and GPU.
- **Gaming overlay:** frame times, GPU temperature and power. Frame timing needs an extra data source (ETW present events on Windows), so it comes after the other widgets.
- **Other data sources** (web APIs, Prometheus, prices) come through a data-source interface in a later phase, together with Fleet.

### 2. Performance tool that explains slowdowns → Insight module

- Works without AI: the history's event finder (`crates/argus-core/src/history/events.rs`) detects spikes and links them to the processes behind them. Insight turns that into a readable timeline ("15:02–15:09: `php-cgi.exe` for site `shop.test` used 90% CPU").
- **With AI:** the assistant answers "why was my PC slow at 3 pm?" from the same data.
- Weekly report: top resource users, new startup items, disk wear, and errors in dev services.

### 3. AI system assistant → Insight module

Fully covered by [ai-plan.md](ai-plan.md): local-first providers, an assistant panel, MCP tools for coding agents, and every action behind a confirmation.

### 4. Behaviour-based security monitor → Guard module

Not an antivirus. Guard watches for suspicious behaviour and hands files to Microsoft Defender for scanning.

- **Persistence watch:** new startup items, services and scheduled tasks, especially those launching `powershell`, `mshta`, `rundll32` or `regsvr32` (Argus's scheduled-task code already flags these).
- **Process oddities:** unsigned programs in user folders, office apps starting shells, programs running from temp folders.
- **Dev exposure checks:** this is where Guard and Dev strengthen each other. Guard warns when:
  - MySQL, Redis or a dev web server listens on all network interfaces rather than only on this machine
  - MySQL's `root` account has no password and is reachable from the network
  - a `.env` file is reachable through a site's URL
  - haskone's local CA has been changed or copied
- **Scan with Defender:** "Scan this file" runs Defender's command-line scanner (`MpCmdRun.exe -Scan -ScanType 3 -File <path>`) and shows the result.

### 5. Fleet or homelab monitor → Fleet module

- The background service on each machine sends metrics to a central dashboard, with alerts for disk health, overheating, and dev services that are down.
- It reuses the web dashboard idea (the website's chart components fed by live data).
- **License:** AGPL section 13 applies. Anyone hosting a modified Fleet dashboard for others must offer its source.
- Last in the order, because it adds a server, accounts and network security to the project.

### 6. Disk health and hardware lifespan tracker → Health module

- Argus already reads SMART and NVMe health in depth, including disks behind USB adapters. Health records it daily in the history store and shows trends: wear percentage, reallocated sectors, total writes.
- Warns before failure, and estimates remaining life from the write rate.
- **Dev link:** shows how much of the disk's writes come from databases and build folders, which Clean can then reduce.

### 7. Startup and bloat cleaner → Clean module

Combined with Mole's ideas (reimplemented in Rust; Mole's CLI is GPL-3.0 and could also be adapted, see [LICENSES.md](LICENSES.md)):

- **Startup scoring:** each startup item, service and scheduled task scored by boot delay (from Windows boot traces) and how often it's used; disable with one-click undo.
- **Developer cleanup:** find and remove rebuildable folders (`node_modules`, `vendor`, `target`, `dist`, `.next`), package caches (npm, Composer, Cargo, pip) and old haskone service versions, sorted by size, with a dry run first.
- **Uninstall leftovers:** folders, registry keys and scheduled tasks left by removed programs.
- **Undo log:** every removal is recorded; files go to the Recycle Bin by default.

### 8. Before/after benchmarking → Bench module

- **System:** record a session, change a driver or setting, record again, then compare the two in the history charts.
- **Dev twist:** benchmark a site under PHP 8.3 against PHP 8.4, OPcache on and off, or Apache against Nginx, using a built-in load test (requests per second, latency, memory), and show the results side by side.

### 9. AI agent activity → Insight module

Shows what AI coding agents (Claude Code, Codex, Gemini CLI, Aider, editor agents) are doing on the machine. Added 2026-12-24 at the user's request. Built in levels, each one usable on its own:

1. **Agents view (no new collectors).** Recognise agent processes by program and command line, group each agent with the processes it started (shells, builds, test runs, servers), and show their CPU, memory, disk and network use over time from the data Argus already collects.
2. **Model usage.** For agents connected through haskone's AI router (`ai_connect`), show requests, tokens, model and cost per tool and per project.
3. **Session logs (opt-in).** Read the agents' own local session files (for example Claude Code's and Codex's) to show the current task, the commands run and the files edited. Off by default, read-only, never sent anywhere; logs and screenshots must not show their contents.
4. **File and network tracing.** Which files an agent read or wrote and which hosts it contacted, as it happens. This needs ETW through the privileged service, so it requires the user's consent first (`AGENTS.md`, hard constraints) and a design of its own.

Phase 2 for levels 1 and 2, phase 3 for levels 3 and 4.

## Order of work

| Phase | Content |
| --- | --- |
| **1** | M0–M5 from [phase-1-plan.md](phase-1-plan.md): Argus rebranded as haskone, plus the Dev module with diagnosis |
| **2** | Linux ([multi-os.md](multi-os.md)); Insight without AI (slowdown timeline, weekly report); Clean (developer cleanup first); Guard's dev exposure checks; AI providers and MCP dev tools; network devices, sharing and AI routing ([network-and-ai.md](network-and-ai.md)); the Board, where agents, people and devices ask and tell ([board.md](board.md)); Brand Studio, a local editor for the brand folders ([branding-and-theming.md](branding-and-theming.md#brand-and-product-management-later)); AI agent activity levels 1 and 2 (idea 9) |
| **3** | macOS ([multi-os.md](multi-os.md)); Dashboards (widget grid, mini overlay); Health trends; Guard's persistence and process watch; AI assistant panel; AI agent activity levels 3 and 4; Bench; several products: brand folders per product, product pages and their release repositories |
| **4** | Gaming overlay; Fleet; external data sources for Dashboards |

Ordering rule: features that use data haskone already collects come before features that need new collectors, servers or accounts.
