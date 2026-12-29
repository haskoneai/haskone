# Linux and macOS

How haskone reaches Linux and macOS with the same features, look and feel as on Windows. Linux is in phase 2 and macOS in phase 3 of the [roadmap](haskone-roadmap.md#order-of-work). Nothing here is built yet. Until a version ships, product text must not claim Linux or macOS availability ([product.md](product.md)). Product text may say "Windows first".

## Decision: port the full app

The full app is ported to the other systems. haskone Lite, the Tauri and React app, does not become the cross-platform product. Electron is not used.

- **Same look and feel.** The full app's UI toolkit is GPUI, from the Zed editor. Zed was built on macOS first, and GPUI runs on macOS (Metal) and Linux. The repository vendors only the Windows parts (`vendor/gpui_platform_windows`, `vendor/gpui_renderer_d3d11`). Upstream already has the macOS and Linux platforms.
- **Lite lacks too much.** Lite would need every page, chart and setting redrawn in React. That duplicates the UI, and the two copies drift apart.
- **No reason for Electron.** Electron means either rewriting the engine in Node or bundling the Rust parts anyway. It also adds about 150 MB to the installer and more memory use to a program that runs in the tray all day.

Lite stays a small server-only app. It may later be dropped. That is a separate decision.

## How much is tied to Windows

Measured on 2026-12-29 by counting the `.rs` files that use Windows APIs (`windows::`, `windows_sys`, `#[cfg(windows)]`):

| Part | Size | Files using Windows APIs |
| --- | --- | --- |
| `src-gpui` (UI, windows, host) | 185k lines | 76 of 355 |
| `argus-view-logic` (UI logic) | 29k lines | 3 of 50 |
| `haskone-core` (local server engine) | 20k lines | 0 of 53 |
| `argus-app` (app services) | 22k lines | 17 of 41 |
| `argus-core` (data collection) | 124k lines | 114 of 276 |

The pages, charts and theme carry over largely unchanged. The work is in the collection layer and in the window and shell code.

## Feature map

| Feature | Windows today | macOS | Linux |
| --- | --- | --- | --- |
| Processes, processor, memory, disk, network | NT APIs | `libproc`, `sysctl`, `host_statistics` | `/proc`, `/sys` |
| Graphics card readings | D3DKMT, vendor libraries | IOKit, limited | NVML, `amdgpu` in `/sys` |
| Sensors (temperature, fans) | privileged service, PawnIO | mostly closed; SMC keys | `hwmon` in `/sys` |
| Services | Service Control Manager | `launchd` | `systemd` over D-Bus |
| Startup apps | Run keys, startup folder, tasks | Login Items, LaunchAgents | XDG autostart, user units |
| Which program holds a file or port | Restart Manager, handle tables | `lsof`, `libproc` | `/proc/<pid>/fd`, `ss` |
| Local `.test` domains | hosts file | `/etc/resolver/test` | `systemd-resolved` or dnsmasq |
| Trusting local HTTPS | Windows certificate store | Keychain | system CA bundle, NSS for browsers |
| Server builds (Apache, Nginx, PHP, databases) | haskone's downloads | prebuilt universal binaries | static builds or distribution packages |
| Tray, taskbar readings | notification area, taskbar band | menu bar item | StatusNotifierItem; no taskbar readings |
| Replace Task Manager | yes | none | none |
| Privileged helper | Windows service | SMAppService helper | polkit action |

The `sysinfo` crate covers the first row on all three systems and is the starting point. Native code adds the rest. A Windows-only feature is hidden where there is no equivalent. It is not imitated.

## Architecture

1. **Collection behind traits.** `argus-core` gets a platform module per system behind the interfaces the UI already reads (snapshots, history, details). Windows keeps its current code. The macOS and Linux modules start from `sysinfo` and grow native readers.
2. **GPUI platforms from upstream.** Vendor `gpui_platform_mac` and the Linux platform next to the Windows one, with the same patch rules as today (`vendor/AGENTS.md`).
3. **Shell code per system.** Tray, window frame, blur, overlays, hotkeys and autostart live behind small host traits in `src-gpui`. Each system implements what it supports.
4. **The engine stays shared.** `haskone-core` already has no Windows code. `haskone-platform` gets macOS and Linux versions of process control, domains and certificate trust.
5. **Data formats stay the same.** Settings, history and observation files are the same on every system. A profile copied between systems keeps working.

Anything that needs administrator rights on macOS or Linux needs the maintainer's consent first, as on Windows (`AGENTS.md`, hard constraints).

## Steps

| Step | Content | Done when |
| --- | --- | --- |
| 0 | Trial: the full app compiles and opens on Linux with stubbed readings, on its own branch | A window with the pages opens. A list of what broke is written down |
| 1 | Linux: Localhost page and `haskone-dev` working, readings from `sysinfo` | A site runs at its `.test` address, and processes and charts show real data |
| 2 | Linux: services, startup apps, file and port holders, tray | The feature map's Linux column is covered or marked as hidden |
| 3 | Linux packages and updates | AppImage plus `.deb` and `.rpm`, signed update feed |
| 4 | macOS: the same steps 1–3 | Notarized `.dmg`, menu bar item, Keychain trust |

Linux goes first. It can be tested in a VM on the development machine, and most fixes there also prepare macOS.

## Testing and costs

- **Linux:** a local VM, plus a Linux job in `check.yml` once step 0 compiles.
- **macOS:** a real Mac or GitHub's macOS runners. On a private repository, macOS minutes count at a higher rate than Linux minutes.
- **Signing:** a macOS release needs an Apple Developer account ($99 a year) for signing and notarization. Without it, Gatekeeper warns that the app is from an unidentified developer.
- **Linux packaging:** decide between AppImage, `.deb` and `.rpm`, and Flatpak before step 3.

## Open questions

- Keep haskone Lite as the small server-only app, or drop it once the full app runs everywhere?
- Which Linux desktops to support first: GNOME and KDE on Wayland, with X11 as best effort?
- Whether macOS should replace the bundled servers with Homebrew ones when Homebrew is installed.
