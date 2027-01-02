<div align="center">

<img src="brands/haskone/logo.svg" width="112" height="112" alt="haskone logo">

# haskone

**One home for your AI, apps and builds**

<!-- languages:start · node scripts/lang-bar.mjs -->
<p align="center">
  <a href="#haskone"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/images/languages/en-active-dark.svg"><img src="docs/images/languages/en-active-light.svg" alt="English" height="32"></picture></a>
  <a href="readme/README.zh-CN.md"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/images/languages/zh-CN-inactive-dark.svg"><img src="docs/images/languages/zh-CN-inactive-light.svg" alt="简体中文" height="32"></picture></a>
</p>
<!-- languages:end -->

[![License](https://img.shields.io/badge/license-AGPL--3.0--or--later-A42E2B?logo=gnu&logoColor=white)](LICENSE)
[![Platform](https://img.shields.io/badge/platform-Windows%2010%20%2F%2011%20(x64%20%C2%B7%20ARM64)-0078D4)](#-system-requirements)
[![Website](https://img.shields.io/badge/website-hask.one-6d6bff)](https://hask.one)

<!-- sponsors:start · node scripts/sponsors.mjs -->
<!-- sponsors:end -->

[AI and routing](#-ai-and-routing) · [Local server](#-local-server) · [System monitor](#-system-monitor) · [Download](#-download) · [Documentation](#-documentation) · [Build](#-build-from-source)

</div>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/guide/localhost-en-dark.png">
  <img src="docs/images/guide/localhost-en-light.png" alt="The Localhost page with the server running: cards for servers, CPU, memory, requests today, issues, builds, databases and disk space, above PHP, MariaDB and Apache and their logs">
</picture>

<br>

haskone brings your cloud and local AI models together behind one address, runs your projects on a local server, and lets you share both with the people on your network, each with a key of their own. It is free and open source.

The local server is in the spirit of Laragon: Apache or Nginx, PHP and MariaDB or MySQL from one folder, with a site for every project at its own `.test` or `.localhost` address over HTTPS. Servers download and check themselves, every project can run its own PHP version, and one click opens a project in your editor.

Built in, there is hask, a chat that talks to any of your models, also those that run on your own computer, and a fast system monitor (processes, performance history, services, file locks and connections). You can see what your projects and your computer are doing without another app.

Products, guides and news are on [hask.one](https://hask.one). The system monitor at haskone's core comes from an open-source project; see [Acknowledgements](#-acknowledgements).

## 🧠 AI and routing

<table>
<tr>
<td width="50%" valign="top"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/images/guide/hask-en-dark.png"><img src="docs/images/guide/hask-en-light.png" alt="The hask page before a question is asked: hask's face, four ways to begin a chat, and the message box with the choice of model"></picture></td>
<td width="50%" valign="top"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/images/guide/intelligence-en-dark.png"><img src="docs/images/guide/intelligence-en-light.png" alt="The Intelligence page: the AI programs running on this PC on the left, and charts of haskone AI's CPU, GPU and memory on the right"></picture></td>
</tr>
</table>

**haskone AI** gives every model one address: cloud providers you add a key for, and models that run on this PC through llama.cpp. Your apps and coding agents use that one address, and haskone AI picks a model or uses the one you choose. The [AI guide](docs/guide/ai.md) covers all of it.

- **hask**: a page of its own to chat with any of those models.
- **Intelligence**: the AI programs on this PC with their CPU, GPU and memory, the sessions of coding agents and the tokens they used, your models and your provider keys.
- **Sharing on your network**: people and devices nearby use your AI, and the apps you run, each with a key of its own that can have daily limits and an end date. A QR code signs a phone in. Your own key never leaves this PC.
- **Starts on its own**: haskone AI and the local server each have a Start and a Stop, on their own pages and on the Welcome page. **Pause all AI** stops haskone's AI and its local models with one button.
- **System insights**: off by default; when on, AI clients on this PC can read its processes, performance and history, read-only.

You manage sharing on the [Routing page](docs/guide/devices.md), which also lists the devices on your network. It is still in progress: turn on **Labs** in Settings to try it, or use the same page of haskone AI's dashboard in the browser.

## 🧰 Local server

The **Localhost** page sets up and runs the stack: servers and versions, builds, databases, local domains, HTTPS, issues and logs. The same stack runs from the command line with `haskone-dev`:

```powershell
haskone-dev --root D:\dev init    # creates the stack folder and a commented haskone.toml
haskone-dev --root D:\dev install php     # downloads and checks a server (also apache, nginx, mariadb)
haskone-dev --root D:\dev start   # starts the web server, PHP and the database; Ctrl+C stops them
haskone-dev --root D:\dev sites   # lists each site's addresses (from another window)
haskone-dev --root D:\dev stop
```

Without `--root`, the stack folder is `HASKONE_DEV_ROOT`, else a `dev` folder in the app's data folder.

- **Sites**: each folder in `www` is a site at `https://<name>.localhost`, served from its `public` or `web` folder when it has one. `<name>.test` addresses need a one-time hosts file change that asks for administrator approval.
- **HTTPS**: a certificate authority made on your PC and limited to `.test` and `.localhost` signs each site's certificate; `haskone-dev trust` adds it to your user's trusted roots.
- **Servers**: `install` downloads Apache, Nginx, PHP and MariaDB versions from their publishers and checks each against a pinned SHA-256; builds you already have (a Laragon or XAMPP folder) work too. Each site can run its own PHP version, and background workers such as queue workers run with the stack.
- **From Laragon**: `haskone-dev import-laragon D:\laragon` takes over Laragon's servers, sites, settings and Procfile workers, and copies its databases, without changing the Laragon folder.
- **With Studio**: a site's **Open in** button, or `haskone-dev studio <site>`, opens it in haskone's visual editor, [Studio](https://hask.one/docs/studio/), where your own AI coding agent changes the page you point at.

See the [dev stack guide](docs/guide/dev-stack.md) for setup, ports and troubleshooting.

## ✨ System monitor

<table>
<tr>
<td width="50%" valign="top"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/images/features/processes-en-dark.svg"><img src="docs/images/features/processes-en-light.svg" width="390" alt="The Processes page switches from the apps view to the process tree; a search for code then leaves Visual Studio Code and its child processes"></picture><br><b>Processes</b>: browse by app, process tree, or list; search, sort, and end a whole tree. Select multiple processes to end them or change priority together, choose CPU cores, inspect handles, modules, and threads, and spot suspected resource leaks.</td>
<td width="50%" valign="top"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/images/features/performance-en-dark.svg"><img src="docs/images/features/performance-en-light.svg" width="390" alt="The Resources page shows CPU utilization, speed, temperature, and power, with a chart for each P-core and E-core"></picture><br><b>Resources</b>: per-core CPU load, speed, temperature, and power, network throughput, plus memory, disk (SMART), and GPU details</td>
</tr>
<tr>
<td width="50%" valign="top"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/images/features/history-en-dark.svg"><img src="docs/images/features/history-en-light.svg" width="390" alt="On the Timeline page, 3 days is chosen from the time range list, then two periods on the chart are clicked in turn, and the busiest processes in each are listed below"></picture><br><b>History</b>: choose a time range and click any moment on the chart to see the busiest processes at that time</td>
<td width="50%" valign="top"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/images/features/files-en-dark.svg"><img src="docs/images/features/files-en-light.svg" width="390" alt="A spreadsheet is dropped onto the window; a dialog lists Excel and Windows Explorer as using it, and one of them is ended"></picture><br><b>File locks</b>: drop a file or folder onto the window to list the processes using it</td>
</tr>
<tr>
<td width="50%" valign="top"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/images/features/rules-en-dark.svg"><img src="docs/images/features/rules-en-light.svg" width="390" alt="HandBrake is right-clicked, its priority is set to Low, and then Efficiency mode is turned on"></picture><br><b>Context menu</b>: set priority, turn on Efficiency mode, or add a rule that applies at every start</td>
<td width="50%" valign="top"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/images/features/ports-en-dark.svg"><img src="docs/images/features/ports-en-light.svg" width="390" alt="A search for 8080 on the Connections page finds the process listening on the port and the one connected to it, and the connection is closed"></picture><br><b>Connections and ports</b>: find connections and their processes by port, and close them</td>
</tr>
<tr>
<td colspan="2" valign="top"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/images/features/ai-en-dark.svg"><img src="docs/images/features/ai-en-light.svg" width="806" alt="An AI client asks why the PC slowed down yesterday afternoon and answers after calling two tools over MCP; beside it, the Timeline page marks 15:05–15:20 and lists the busiest processes in that span"></picture><br><b>System insights</b>: AI clients on this computer can read processes, performance, history, services and startup items through MCP, read-only and off by default (<a href="docs/guide/settings/ai-access.md">guide</a>)</td>
</tr>
</table>

<table>
<tr>
<td width="50%" valign="top"><b>Services and startup apps</b><br>Start, stop and delete services, change their startup type, and enable, disable or delete startup apps. Startup includes non-system scheduled tasks and supports filtering by the “Location” column.</td>
<td width="50%" valign="top"><b>Tray and monitors</b><br>The tray icon shows live CPU usage, and the desktop and taskbar monitors keep readings on screen; <kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>Esc</kbd> shows or hides the window at any time</td>
</tr>
<tr>
<td width="50%" valign="top"><b>Task Manager replacement</b><br>Can <a href="docs/architecture/task-manager.md">replace Windows Task Manager</a> and open on <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>Esc</kbd>; runs new tasks and restarts Windows Explorer. Run new task offers five choices under Run as.</td>
<td width="50%" valign="top"><b>Look and themes</b><br>Mica backdrop, following the system accent color and light or dark theme, plus theme files of your own; 14 interface languages, English by default</td>
</tr>
<tr>
<td width="50%" valign="top"><b>Local dev stack</b><br>Apache or Nginx, PHP and MariaDB or MySQL from one folder, with a site per folder of <code>www</code> and HTTPS from a local certificate authority (<a href="docs/guide/dev-stack.md">guide</a>)</td>
<td width="50%" valign="top"><b>Permissions and privacy</b><br>Every process is visible to a standard user; the privileged service and administrator startup are optional. No usage telemetry or automatic crash reporting (<a href="PRIVACY.md">privacy policy</a>)</td>
</tr>
</table>

<sub>The demos above are illustrative animations of the system monitor.</sub>

## ⚡ Comparison with Windows Task Manager

| | haskone | Windows Task Manager |
| --- | --- | --- |
| Switching pages and sorting | 28–52 ms | 127–871 ms |
| Cold start | 739 ms | 2970 ms |
| Resource usage history | 30 days by default; shows the busiest processes at any past moment | Performance charts show the last 60 seconds |
| Hardware readings | CPU temperature (requires kernel sensors) and power, disk health and SMART attributes | No CPU temperature or disk health |
| Troubleshooting | File locks, connections and ports, resource leak alerts | None; connections and file handles need Resource Monitor |

Times are medians measured by the upstream project on an idle PC, from the mouse click (for a cold start, from launching the program) until the window shows the complete target view. For the full comparison and test conditions, see [Comparison with Windows Task Manager](docs/start/comparison.md).

## 📦 Download

Download the installer or the portable version from [hask.one](https://hask.one) or this repository's [releases page](https://github.com/haskoneai/haskone/releases). Until the first release, [build it from source](#-build-from-source).

See [Installation and updates](docs/start/install.md) for the differences between the installed and portable versions, verifying downloads, and updating.

## 💻 System requirements

- **Operating system**: Windows 10 version 22H2 (build 19045) or later, including Windows 11 (x64 and ARM64)
- **Graphics**: a graphics device and driver supporting DirectX 11

See [compatibility](docs/guide/hardware-data.md#system-compatibility) for tested Windows versions, feature differences, and permission requirements.

## 🔑 Keyboard shortcuts

| Action | Keys |
| --- | --- |
| Switch pages | <kbd>Ctrl</kbd>+<kbd>1</kbd> … <kbd>Ctrl</kbd>+<kbd>9</kbd> |
| Next / previous page | <kbd>Ctrl</kbd>+<kbd>Tab</kbd> / <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>Tab</kbd> |
| Search the current page | <kbd>Ctrl</kbd>+<kbd>F</kbd> |
| Temporarily pause updates | Hold <kbd>Ctrl</kbd>; release to resume (Processes and Resources) |
| Open details | <kbd>Enter</kbd> |
| End task | <kbd>Alt</kbd>+<kbd>E</kbd> or <kbd>Delete</kbd> (<kbd>Shift</kbd>+<kbd>Delete</kbd> skips the confirmation) |
| Show or hide the window (global) | <kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>Esc</kbd> |

The full shortcut list is available in Settings → Keyboard shortcuts → View shortcuts, and further usage details are covered in the [user guide](docs/guide/README.md).

## 📚 Documentation

The documentation is written in English (`docs/`) and translated into Chinese (`docs-zh/`).

| Document | Overview |
| --- | --- |
| [Getting started](docs/start/quick-start.md) | Quick start, installation and updates, comparison with Windows Task Manager |
| [User guide](docs/guide/README.md) | Interface and operations, background tray and shortcuts, settings, the dev stack, hardware data sources and limitations |
| [Development guide](docs/development/README.md) | Environment and commands, builds and caches, performance baselines and measurement |
| [Architecture](docs/architecture/README.md) | System layers and data flow, tech stack, module responsibilities |
| [Design](docs/design/README.md) | Design principles, chart animation, window appearance and materials |
| [Known issues](docs/known-issues.md) | Known limitations of the current version |
| [Changelog](changelog/en-US.md) | Changes in each release |

## 🔧 Build from source

Prerequisites:

- Rust `stable-x86_64-pc-windows-msvc` or `stable-aarch64-pc-windows-msvc` toolchain (1.100.0 or later)
- Node.js 26.x from 26.15.0 (24.x LTS from 24.24.0 is also supported) and pnpm 12.29.0
- Visual Studio Build Tools ("Desktop development with C++" workload)

Run the following commands in PowerShell from the repository root:

```powershell
.\start.bat           # development mode: Rust and resource changes rebuild and restart automatically; a failed build keeps the running instance
.\start.bat build     # release build: outputs target\release\argus.exe, installed as haskone.exe
cargo build -p haskone-cli --release   # the dev stack command: target\release\haskone-dev.exe
```

For code checks, packaging the installer, and cleaning caches, see the [development guide](docs/development/README.md).

## 🤝 Contributing

Issues and pull requests are welcome; please read the [contributing guide](.github/CONTRIBUTING.md) first. Report security vulnerabilities privately as described in the [security policy](.github/SECURITY.md).

## 🧭 Roadmap

See the [changelog](changelog/en-US.md) for released changes and the [roadmap](docs/roadmap.md) for planned work. Current priorities include the following.

- [ ] **First release**: signed updates, an installer and the website
- [ ] **Linux and macOS**: the dev stack first, then the system monitor

<a id="code-signing-policy"></a>

## 🔐 Code signing policy

haskone releases are not code-signed yet. Until they are, Windows SmartScreen may say the installer is from an "unknown publisher" the first time it runs. Download haskone only from this website or the project's GitHub releases; there, choose **More info** and then **Run anyway**.

When signing is set up, this page will name the signing service, the people who approve each signature, and what is signed: the application, its helpers, the uninstaller and the installer, all built from this repository's source by GitHub Actions. Bundled third-party programs keep their original signatures.

Signing or not, in-app updates check every installer and version number against a separate release key (Minisign) before they install anything.

What haskone sends over the network, and when, is in the [privacy policy](PRIVACY.md).

## 🙏 Acknowledgements

haskone is a fork of [Argus](https://github.com/Ray-lea/Argus), the Windows task manager by [@Ray-lea](https://github.com/Ray-lea) and its contributors, and builds on these open-source projects, with sincere thanks:

| Project | Used for |
| --- | --- |
| [Argus](https://github.com/Ray-lea/Argus) | The task manager: collection layer, interface, privileged service and installer |
| [GPUI Kit](https://gpui-kit.com/) | Native desktop components, windows, tables, and charts |
| [windows-rs](https://github.com/microsoft/windows-rs) | Rust bindings for Windows native APIs |
| [rcgen](https://github.com/rustls/rcgen) | The dev stack's local certificate authority and site certificates |
| [Biome](https://biomejs.dev/), [NSIS](https://nsis.sourceforge.io/) | Development checks and Windows packaging |
| [serde](https://serde.rs/), [reqwest](https://github.com/seanmonstar/reqwest) and other Rust crates | Serialization, networking, and other foundational functionality |
| [PawnIO](https://pawnio.eu/), [PawnIO.Modules](https://github.com/namazso/PawnIO.Modules) | Signed driver and collection modules behind the optional kernel sensors |
| [ZenStates-Core](https://github.com/irusanov/ZenStates-Core), [LibreHardwareMonitor](https://github.com/LibreHardwareMonitor/LibreHardwareMonitor), [GNR-SMU](https://github.com/Kyworn/gnr-smu) | CPU register layout references such as AMD SMU tables |
| [Intel IGCL](https://github.com/intel/drivers.gpu.control-library), [AMD ADL](https://github.com/GPUOpen-LibrariesAndSDKs/display-library) | GPU telemetry interfaces |

All third-party components and their license notices are listed in [THIRD-PARTY-NOTICES.txt](THIRD-PARTY-NOTICES.txt). This repository's history starts with haskone's first public version; Argus's history is in [its repository](https://github.com/Ray-lea/Argus).

<!-- supporters:start · node scripts/supporters.mjs -->
<!-- supporters:end -->

## 📄 License

haskone is free software, released under the [GNU Affero General Public License](LICENSE), version 3 or (at your option) any later version (`AGPL-3.0-or-later`).

<div align="center">
<br>
<sub>haskone · AI and routing, local server and system monitor · © 2026 haskone contributors · Based on Argus, © 2026 Argus contributors</sub>
</div>
