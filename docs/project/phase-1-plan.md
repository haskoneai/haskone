# Phase 1 plan: local development environment

Status: draft, 2026-12-19; progress updated 2026-12-23. Product name: **haskone**, website hask.one (renamed from Yankhara on 2026-12-24; before that, the working name SystemStack). The internal names followed on the same day: the crates, the `haskone-dev` command, `haskone.toml`, the identifier `dev.haskone.app` and the brand folder `brands/haskone`. A stack, its `yankhara.toml`, the remembered stack folder and AI tool connections from before the rename are still found and taken over; the app's own settings and history in the earlier data folder are not carried over. Work is on branch `yankhara/m0`. M1 to M4 are built and tested on Windows from the `haskone-dev` command line, except the checks that need a test machine. M5 has started: the app has a Localhost page, with its server versions screen. See [dev-stack.md](dev-stack.md) for what is built and checked.

## 1. What phase 1 delivers

One open-source app with two parts:

- **System:** everything Argus does today on Windows (processes, performance, history, services, startup items, connections, file locks, sensors, desktop and taskbar monitors, the AI bridge), kept intact. Equivalents for macOS and Linux follow in phase 2 ([section 3](#3-platforms)).
- **Dev environment:** a new module in the style of Laragon, FlyEnv and LaraEnv.

The two parts share one window, tray icon, settings and updater, and they strengthen each other. The dev-environment module's distinguishing feature is **diagnosis**, built on the System part's data: when a service won't start, haskone says exactly why ("port 80 is held by IIS", "`ibdata1` is locked by an old `mysqld.exe`") and offers the fix.

### In scope

| Area | Phase 1 |
| --- | --- |
| Services | Apache (default, for `.htaccess` sites such as Laravel and WordPress), Nginx, PHP (FastCGI, several versions side by side), MariaDB/MySQL, Redis (see [open decisions](#12-open-decisions)) |
| Sites | Each folder in `www/` becomes `https://<folder>.test` automatically, with `*.<folder>.test` subdomains |
| Workers | Per-site background commands (queue workers, schedulers) started with the stack, restarted on crash, with their own logs |
| Import from Laragon | Point haskone at an existing Laragon folder: it picks up `www/` sites, document root, ports, SSL preference and `Procfile` workers, and can reuse the open-source binaries already in `bin/` |
| HTTPS | A local certificate authority, trusted once, that issues a certificate per site |
| Versions | Download, verify and switch PHP and MariaDB versions; per-site PHP version |
| Diagnosis | Port conflicts, file locks, crashed services and logs, using Argus's existing code |
| App | Tray icon, start/stop all, site list, service list, logs, settings |
| Distribution | Installer and portable ZIP, signed auto-updates (reusing Argus's updater) |

### Not in phase 1

PostgreSQL, Node/Python version management, one-click app installs (Laravel, WordPress), mail capture, the cleanup tools from Mole, dashboards, macOS and Linux builds. The architecture below keeps all of these possible.

No existing Argus feature is removed or reduced on Windows. Phase 1 changes to Argus code are limited to renaming, the new navigation entries for the dev-environment screens, and moving Windows-specific calls behind the platform layer where the dev-environment module needs them.

## 2. License and repository

- **License: AGPL-3.0-or-later.** Argus is AGPL, so any project that keeps its code must be too. This suits an open-source project. Users who change haskone and offer it over a network must share their changes.
- **Keep the upstream history.** Start the new repository from this clone so authorship stays visible, and keep Argus's copyright notices and `THIRD-PARTY-NOTICES.txt`. Add the Argus repository as an `upstream` remote so fixes to the shared code can be pulled in.
- **Code from other projects:** FlyEnv (BSD-3-Clause) and LaraEnv (Apache-2.0) code may be used, keeping their notices. Mole's CLI (GPL-3.0) may be used later. **Nothing from Laragon** (proprietary). See [LICENSES.md](LICENSES.md).
- **Branding:** the name "Argus", its logo, `argustask.com`, its sponsor list and its community channels belong to the upstream project and must all be replaced. Branding comes from a build-time brand folder and theming from run-time theme files: see [branding-and-theming.md](branding-and-theming.md) and [section 11](#11-website).

## 3. Platforms

**Windows first; macOS and Linux are designed in from the start and shipped in phase 2.**

What blocks a direct port of Argus (measured 2026-12-19):

- `argus-core` (about 115,000 lines of monitoring code) calls the Windows API almost everywhere.
- The interface (`src-gpui`, about 158,000 lines) is mostly portable: 67 of its 293 files call the Windows API directly, and the rest go through GPUI.
- Argus's vendored GPUI copy contains only the Windows backend, with custom patches to its Direct3D renderer (Mica backdrop, chart layers, text rendering). Upstream GPUI (the Zed editor's toolkit) supports macOS (Metal) and Linux (Wayland and X11).

How the project avoids the same trap:

- All of the dev-environment logic (catalog, versions, supervisor, sites, certificates, configuration templates) is written in plain, platform-neutral Rust.
- Every operating-system detail sits behind a small `Platform` interface with one implementation per OS.
- On Windows, everything uses `argus-core` at full depth. On macOS and Linux, new `system-macos` and `system-linux` crates provide the same data types from each OS's own sources (table below), so the existing screens work unchanged wherever the data exists.

**System features on macOS and Linux.** Target for phase 2. "Partial" means the feature exists but with less detail than on Windows.

| Argus feature (Windows) | Linux source | macOS source |
| --- | --- | --- |
| Processes, CPU, memory, disk, network per process | `/proc`, `/sys` | `libproc`, `sysctl` |
| Process actions: end, priority, affinity | Signals, `setpriority`, `sched_setaffinity` | Signals, `setpriority`; no affinity (partial) |
| GPU usage | NVML (NVIDIA), `amdgpu`/`i915` in `/sys` and `fdinfo` | IOKit / IOReport (partial) |
| Sensors: temperature, fans, power | `hwmon`, `powercap` (RAPL) | SMC (undocumented, partial) |
| Kernel sensor driver (PawnIO) | Not needed: `hwmon` covers it | Not available |
| Disk health (SMART, NVMe) | `ioctl` on block devices (needs permission) | IOKit (partial) |
| Battery | `/sys/class/power_supply` | IOKit power sources |
| History store and charts | Platform-neutral, reused as is | Platform-neutral, reused as is |
| Services | `systemd` (D-Bus) | `launchd` (`launchctl`) |
| Startup items | `systemd --user`, XDG autostart, cron | Login items, LaunchAgents and LaunchDaemons |
| Network connections with owning process | `/proc/net` + `/proc/<pid>/fd` | `libproc` (`lsof` equivalent) |
| Which process locks a file | `/proc/<pid>/fd` | `libproc` |
| Run as another user or as administrator | `pkexec` | Authorization Services |
| Taskbar and desktop monitors, tray | Tray (StatusNotifier); no taskbar embedding | Menu bar extra; no taskbar embedding |
| AI bridge (MCP) | Unix socket in place of the named pipe | Unix socket in place of the named pipe |

| Concern | Windows | macOS | Linux |
| --- | --- | --- | --- |
| Run as a background service | Windows service (Argus's `argus-service` pattern) | `launchd` agent | `systemd --user` unit |
| Edit the hosts file | Privileged helper | Privileged helper | Privileged helper (polkit) |
| Trust the local CA | Windows certificate store | Keychain | System store + NSS (Firefox, Chrome) |
| Bind ports 80/443 | Allowed for normal users | Allowed for normal users (10.14+) | Needs `CAP_NET_BIND_SERVICE` on the binaries, or a forward from 8080/8443 |
| Who owns a port | `argus-core::connections` | `lsof -iTCP -sTCP:LISTEN` | `ss -ltnp` |
| Who locks a file | `argus-core::filelock` | `lsof` | `lsof` / `/proc` |
| Service binaries | Official ZIPs (php.net, nginx.org, mariadb.org) | Static builds or Homebrew | Static builds or distribution packages |

## 4. Architecture

```text
crates/
  haskone-core/        platform-neutral: catalog, versions, supervisor, sites, certificates, templates
  haskone-platform/    the Platform interface + windows/ macos/ linux/ implementations
  haskone-helper/      small privileged helper: hosts file, trust store, service registration
  argus-core/           kept in full: Windows monitoring (the System part on Windows)
  system-linux/         phase 2: the same data types for Linux
  system-macos/         phase 2: the same data types for macOS
  argus-app/            kept: application state, commands, settings; gains the dev-environment commands
  argus-service/        kept: Windows background service and kernel sensors
  argus-update-signature/  kept as is: signed update manifests
src-gpui/               kept: the whole Argus interface, plus the new dev-environment screens
vendor/gpui-pre*/       kept on Windows; upstream macOS and Linux backends added in phase 2
```

Crate names starting with `argus-` stay as they are in phase 1 to keep upstream merges easy. Only names users see (window title, executable, installer, website) change.

### What is reused from Argus

| Argus part | Used for |
| --- | --- |
| [connections.rs](../../crates/argus-core/src/connections.rs) | Which process holds a port: the core of conflict diagnosis |
| [filelock.rs](../../crates/argus-core/src/filelock.rs) | Which process locks a data file or log |
| `argus-core` services and processes | Detect IIS, other MySQL installs, other stacks (XAMPP, Laragon) already running |
| [uac_pipe.rs](../../crates/argus-app/src/tasks/uac_pipe.rs) pattern | The secure channel between the app and the privileged helper |
| `argus-update-signature`, updater | Signed auto-updates, also for downloaded service binaries |
| Packaging (`packaging/`, NSIS scripts, SignPath workflow) | Installer and code signing |
| Settings store (atomic writes, crash recovery) | haskone settings and site configuration |

### Processes at run time

```text
  UI (tray + window)  ──commands──▶  argus-app (user)
                                         │
                       ┌─────────────────┼──────────────────────┐
                       ▼                 ▼                      ▼
                 supervisor        platform layer        haskone-helper (elevated,
          (starts nginx, php-cgi,   (ports, locks,        only when needed: hosts,
           mariadb, redis; reads    services)             trust store)
           logs; restarts on crash)
```

The UI and the supervisor run as the user. Only the helper runs elevated, and it accepts a short, fixed list of requests (add/remove a hosts entry, install/remove the haskone CA), each validated, over a pipe restricted to the calling user as Argus does today.

## 5. Service catalog

Every service is described by a data file, not code, so new services and versions can be added by contributors without touching Rust.

```toml
# catalog/nginx.toml
id = "nginx"
name = "Nginx"
kind = "web"
ports = [80, 443]

[[versions]]
version = "1.29.3"
[versions.windows-x64]
url = "https://nginx.org/download/nginx-1.29.3.zip"
sha256 = "<pinned>"
entry = "nginx-1.29.3/nginx.exe"

[run]
args = ["-p", "{root}", "-c", "{config}/nginx.conf"]
ready = { tcp = 80 }
stop = { args = ["-s", "quit"] }
logs = ["{root}/logs/error.log"]
```

- Downloads are checked against the pinned SHA-256 before they are unpacked. The catalog itself ships signed with the app and is updated through the same signed channel.
- Installed versions live in `bin/<service>/<version>/`, and configuration is generated from templates in `etc/`. Switching versions changes only which folder the supervisor starts.

**Lessons from a real Laragon install.** A working Laragon setup (`D:\laragon`, used only for reference; see [LICENSES.md](LICENSES.md)) shows what users depend on and where haskone can do better:

| Laragon | What haskone does |
| --- | --- |
| `usr/packages.conf`: a plain `name=url` list of downloads, with no checksums | Catalog entries carry pinned SHA-256 values and ship signed |
| One generated Apache file per site (`etc/apache2/sites-enabled/auto.<site>.test.conf`) with a wildcard alias | Same result, generated from haskone's own templates and checked with `httpd -t` before reload |
| `usr/Procfile`: one line per background command, with environment variables and working folder | Workers declared per site in `haskone.toml`; haskone also reads an existing `Procfile` on import |
| `usr/sites.conf`: quick-app sources and automatic database creation | Phase 2 (one-click apps) |
| Settings in `usr/laragon.ini` | Read once by the importer |

The importer only reads Laragon's settings and folders. It never runs, copies or modifies `laragon.exe`, and it never changes the Laragon folder.

## 6. Sites, `.test` addresses and HTTPS

- **Discovery:** each folder in `www/` becomes a site; `public/` or `web/` is used as the document root when it exists (Laravel, Symfony). A `haskone.toml` in a site can set its PHP version or root.
- **Addresses:** `.test` is reserved for testing (RFC 2606), so it never clashes with real domains. Phase 1 writes one hosts-file entry per site through the helper. A local DNS resolver that answers `*.test` comes later, if hosts-file editing turns out to be a nuisance.
- **HTTPS:** on first run, haskone creates its own certificate authority (for example with the `rcgen` crate) and asks once to trust it. It then issues a certificate per site. The CA's private key stays on the machine, readable only by the user. Uninstalling removes the CA from the trust store.
- **Web server configuration:** generated per site from a template, then checked with `httpd -t` or `nginx -t` before reload, so a bad configuration never takes running sites down.

## 7. Diagnosis: the distinguishing feature

When a service fails to start, haskone collects evidence and shows one plain finding with an action.

| Symptom | Check | Finding and action |
| --- | --- | --- |
| Port 80/443 busy | Port owner via `argus-core::connections` | "Port 80 is used by Skype (PID 4312)": **Stop it** / **Use port 8080** |
| Port 80 owned by PID 4 (System) | The owner is Windows' HTTP.sys; ask which service registered the URL (`netsh http show servicestate`) | "IIS (W3SVC) holds port 80": **Stop IIS** (needs the helper) |
| Port 3306 busy | Owner process + Windows services | "Another MySQL service (`MySQL80`) is running": **Stop** / **Use port 3307** |
| MariaDB won't start | File locks on the data folder via `filelock` | "`ibdata1` is locked by `mysqld.exe` from XAMPP": **End that process** |
| Service exits at once | Last lines of its error log + exit code | Shows the relevant log lines, not a generic error |
| HTTPS warning in the browser | CA present in the trust store, certificate valid for the name | "Firefox does not use the Windows store": explains the one setting to change |

Every action asks for confirmation and states exactly what it will stop or change.

## 8. Phase 1 screens

1. **Home:** start/stop all, each service's state and port, the list of sites with clickable `https://…test` links.
2. **Sites:** add, remove, open folder, open in browser and terminal, per-site PHP version.
3. **Services:** versions installed and available, install and remove, configuration file shortcuts, logs.
4. **Diagnosis:** findings as in section 7, shown automatically on failure and available on demand.
5. **Tray:** start/stop, open a site, open the app.
6. **Settings:** document root, ports, start with Windows, update channel.

## 9. User interface choice

**Decision: keep GPUI.** Keeping all of Argus's Windows features means keeping its interface: about 158,000 lines that would take years to rewrite in another toolkit.

| | GPUI (chosen) | Tauri 2 + React (rejected) |
| --- | --- | --- |
| Argus's existing screens | Kept as they are | Rewritten from scratch |
| macOS and Linux | Upstream GPUI backends (Metal; Wayland/X11) added to the vendored copy in phase 2. Argus's Direct3D-only effects (Mica, some chart layers) need Metal/Vulkan versions or plain fallbacks | Works everywhere |
| Smoothness | Excellent | Very good |
| Contributors | Fewer people know GPUI | Many know React |

The new dev-environment screens are written in GPUI using Argus's existing component library (tables, dialogs, charts), so they look and behave like the rest of the app. The website's `replica/` React components stay website-only, as they are in Argus today.

## 10. Milestones

| # | Milestone | Done when |
| --- | --- | --- |
| M0 | Groundwork | Renamed product and branding, the full Argus app builds and passes its own checks (`start.bat check`) on Windows, `haskone-core` and `Platform` skeletons, AGPL notices in place |
| M1 | Run one stack | Apache + one PHP version + MariaDB start and stop from a command line; logs captured; restart on crash |
| M2 | Sites and HTTPS | `www/hello` opens as `https://hello.test` with a trusted certificate; the helper edits the hosts file; Nginx works as an alternative |
| M3 | Versions, workers, import | Install, verify, switch and remove PHP and MariaDB versions from the catalog; per-site PHP version; workers; a copy of a real Laragon folder imports with all sites working |
| M4 | Diagnosis | All findings in section 7 work on a test machine with IIS, Skype and XAMPP installed |
| M5 | App and release | The dev-environment screens and tray entries alongside every existing Argus feature, installer and portable ZIP, signed updates, documentation, public 0.1 release |

**Phase 2.** The full module roadmap, including the earlier project ideas, is in [haskone-roadmap.md](haskone-roadmap.md).

1. **Linux:** upstream GPUI Linux backend, `system-linux`, dev environment (systemd user units, polkit helper). Linux comes first because its data sources are documented and open.
2. **macOS:** upstream GPUI macOS backend, `system-macos`, dev environment (launchd, Keychain), code signing and notarization.
3. Dev-environment additions: PostgreSQL, Node and Python versions, one-click apps, mail capture, Mole-style cleanup.
4. Network monitoring, sharing on the local network, and AI routing for homes and small businesses: see [network-and-ai.md](network-and-ai.md).

Each milestone ships with automated tests for `haskone-core` and a manual checklist on a clean Windows 10 and Windows 11 machine.

## 11. Website

The website in `website/` becomes haskone's site. Keep the engineering, replace the content.

**Keep:**

- Next.js static export, deployed to Cloudflare as a static site with no server (downloads, update feed and the reasons: [hosting.md](hosting.md)).
- The Fumadocs documentation setup, which renders the Markdown in `docs/`.
- The multi-language routing and language switcher (start with English; add languages when translators volunteer).
- The theme handling and the page-transition and motion work.
- The "live app replica" technique: a React copy of the app's screens running on simulated data. For haskone it shows services starting, sites appearing and a port conflict being diagnosed.

**Replace or remove:**

- All Argus names, logos, screenshots and colors; `argustask.com` URLs and the `site.jsonc`, `downloads.jsonc` and `updates.jsonc` Cloudflare configuration.
- The scripts that read releases and documentation from `Ray-lea/Argus`: point them at the new repository.
- The sponsor section (including the paid `zhenapi.ai` placement) and the QQ, Discord and Telegram links.
- The Argus replica's process and history pages; keep only the chart pieces the new replica needs.

**New pages:** home (pitch, replica, feature tour), download, documentation, comparison with Laragon/XAMPP/FlyEnv (factual, no logos), changelog, contribute.

The site reads the same brand file as the app ([branding-and-theming.md](branding-and-theming.md)). Its rebranding starts once the domain is chosen.

## 12. Open decisions

| Decision | Options | Recommendation |
| --- | --- | --- |
| Product name and domain | Name: haskone, written in lowercase (2026-12-24, was Yankhara). Domain: hask.one. GitHub organization: github.com/haskoneai (2026-12-24); repository `haskoneai/haskone` (private from 2026-12-25, recreated as the public `haskoneai/haskoneai` on 2026-12-29, renamed back on 2026-12-31); `brand.json` `repository` stays empty until the first release, since setting it ends the website's unreleased mode and points update checks there | Needed before the website work and the first release |
| UI toolkit | Decided: GPUI ([section 9](#9-user-interface-choice)) | |
| Redis on Windows | No official Windows build. Options: a community build, Memurai (proprietary), Valkey via WSL, or leaving it out of phase 1 | Ship a well-known community build marked "community", or move Redis to phase 2 |
| MySQL or MariaDB | Both offer Windows ZIPs | MariaDB first (GPL, no account needed to download); MySQL in phase 2 |
| Code signing | SignPath (free for open source, already used by Argus) or a paid certificate | SignPath |

## 13. Risks

- **Scope.** Each of the reference projects is years of work. Phase 1 deliberately stops at four services and one standout feature.
- **Antivirus false alarms.** A tool that downloads servers, edits the hosts file and installs a CA looks suspicious. Code signing, pinned checksums and a clear explanation before each elevated step reduce this.
- **Local CA security.** A stolen CA key could be used to intercept that user's HTTPS traffic. The key never leaves the machine, is readable only by the user, and is limited to `.test` names where the platform supports name constraints.
- **Upstream drift.** Pulling Argus fixes gets harder as code diverges. Keep `argus-core` changes minimal and in separate files.
- **Cross-platform debt.** If Windows-only code leaks into `haskone-core`, the macOS and Linux ports become rewrites. CI should build `haskone-core` on all three OSes from M0, even before those platforms ship.
