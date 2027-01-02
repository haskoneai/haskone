# hask Code, the full code editor

A plan for a full code editor under haskone's name, with extensions from Open VSX. It is a program of its own. [Studio](studio.md), the visual editor, is a feature of haskone. Written 2026-12-30. Only the trial build (step 0) exists, and nothing outside this page should announce it yet.

## Recommendation

Build it in two steps, and decide on the second after seeing the first:

1. **A haskone extension** for VS Code, VSCodium, Cursor and the other editors built on VS Code. It brings the local server, haskone AI and the running page into the editor people already use.
2. **The IDE edition:** VS Code's open-source base with haskone's name and look, Open VSX as its extension gallery, and that same extension built in.

The extension is needed for the IDE anyway, so step 1 is not lost work if step 2 is dropped. It also avoids the largest cost of an IDE: following a base that now has a stable release every week.

Two things can stop step 2: Open VSX's terms if the IDE is ever sold ([below](#open-vsx)), and the upkeep.

## Why Studio cannot simply get extensions

Studio is a changed copy of Gui, an Electron program. Its Code view uses Monaco, which is only the text editor of VS Code. Extensions also need VS Code's extension host, workbench, debugger, terminal and source control.

| Base | For | Against |
| --- | --- | --- |
| **Code - OSS**, VS Code's source (MIT) | Extensions work as their authors tested them; familiar to users | Weekly releases to follow; every changed line can conflict |
| Eclipse Theia, a framework for building IDEs | Made to be branded and extended, runs VS Code extensions | Own implementation of the extension API, so some extensions may differ; not tried |
| Adding an extension host to Studio | One program | Rebuilding much of VS Code inside Gui, and following two bases |

Chosen: Code - OSS. Theia is the fallback if the trial build shows that the upkeep is too much.

## What the user gets

**First version, Windows x64:**

- The editor, terminal, debugger, Git and search of Code - OSS.
- Extensions from Open VSX, searched and installed as in VS Code.
- A **haskone** side bar: builds with start, stop and open; server state; issues; logs.
- The running page beside the code, with **pick an element** to send it to the agent.
- haskone AI as a model choice, through the router at `127.0.0.1:31415`. The key is asked for at each start and written to no file, as in Studio.
- haskone's theme, icon and greeting. No account, no usage data, no Copilot set up in advance.
- An offer, never automatic, to bring over settings, shortcuts and the list of extensions from VS Code.

**Not in the first version:** all of Studio's visual tools (voice, recordings, phone previews, starters), settings sync, remote development of our own, Linux and macOS. **Open in Studio** covers the visual tools.

## How it is built

- **A project of its own**, as Studio is. It keeps scripts and changes, not a copy of VS Code's source. `upstream.json` names the exact version; the build fetches it, applies the changes, and stops at the first one that does not fit.
- **As few patches as possible.** The name, icon, data folder, link type and gallery address are values in `product.json`. Everything else that is haskone's goes in the built-in extension, which uses only the public extension API. Goal: at most 10 patches, each with its reason.
- **VSCodium as the model.** It is a set of scripts that builds VS Code without Microsoft's branding and usage data, with Open VSX. Reuse what fits rather than working it out again.
- **Names from `brands/`**, as in the other products, with a test that builds the made-up `contoso` brand.
- **Its own identity:** program id, data folder and extensions folder, so it runs beside VS Code and never changes VS Code's files.

## The running page

Studio picks elements with Electron features that an extension does not have. In the extension, the page opens in a panel through a small proxy on `127.0.0.1` that adds the picking script. The proxy accepts only builds of the local server, and only from that panel. The first thing to test is whether sign-ins, live reload and strict page security rules (CSP) survive this.

## Open VSX

Open VSX is the open extension registry run by the Eclipse Foundation. It has most of what haskone's users need, but its free plan has limits.

### What it has

Checked on 2026-12-30 through Open VSX's public API:

| Need | Available | Missing |
| --- | --- | --- |
| AI agents | Claude Code, Codex | GitHub Copilot Chat |
| Web | ESLint, Prettier, Tailwind CSS, Vue, Svelte | |
| PHP | Intelephense, PHP Debug (Xdebug) | |
| Python | Python, basedpyright | Pylance |
| C and C++ | clangd | Microsoft C/C++ |
| Rust, Go | rust-analyzer, Go | |
| Remote work | Open Remote - SSH | Microsoft Remote - SSH |
| Git | GitLens | |

This suits haskone's users, who mostly write web and PHP code. C# is the weak spot: Microsoft's debugger is licensed only for its own builds.

Microsoft's Marketplace is not used. Its terms allow its extensions only in Microsoft's products. The IDE does not offer a way around that.

### Limits and cost

| Plan | Price a year | Sustained requests |
| --- | --- | --- |
| Free | €0 | Under 3 a second, "not intended for commercial offerings" |
| Enterprise | €100,000 | Up to 15 a second |
| Enterprise XL | €500,000 | Up to 50 a second |

Source: [Open VSX pricing](https://managed.open-vsx.org/pricing/) and its [rate limits](https://github.com/EclipseFdn/open-vsx.org/wiki/rate-limiting), read 2026-12-30.

- **Free and open source:** fits the free plan as described. Open-source projects can ask for higher limits. The pages do not say whether an IDE's users count together or separately; the wiki suggests counting by network address.
- **Sold, or part of a paid product:** the free plan is not meant for it. The first paid plan would likely cost more than the IDE earns.
- **Before step 2 starts,** the owner asks the Eclipse Foundation in writing about both cases. Open VSX's own terms of use could not be read by the tools used here and need reading.
- **Fallback:** a small registry of our own with the extensions we recommend. Each extension's license must allow that, and those of Claude Code and Codex may not.

### Safety

Extensions run with all the user's rights. In 2026 the GlassWorm attacks put malware into Open VSX, through stolen publisher accounts, look-alike names and extensions that turned harmful in a later update ([Socket](https://socket.dev/blog/open-vsx-transitive-glassworm-campaign)). So:

- Workspace trust stays on, and nothing installs without the user's click.
- Recommended extensions are a short list of exact names from verified publishers, reviewed at each release.
- Automatic extension updates wait a few days, unless the user updates by hand.
- The IDE follows a list of known harmful extensions and turns those off.
- An extension that brings others along shows them before installing.

The last three may need patches; the trial build finds out.

## Steps

Each step ends with something to look at and a decision.

| Step | Work | Done when |
| --- | --- | --- |
| **0. Trial build** | Build Code - OSS with haskone's name and Open VSX. Measure build time, disk, size, start time and memory. Try the extensions in the table above. Try the page panel. Move the changes from one upstream release to the next. | Numbers and a list of what fails are written here |
| **1. Extension** | Side bar, server control, logs, haskone AI, page panel with element picking | It works in VS Code and VSCodium, and a haskone site can be edited, previewed and changed by an agent |
| **Decision** | Build the IDE, or stop at the extension | The owner decides, using the checks below |
| **2. IDE edition** | The build project, brand, built-in extension, safety rules, import from VS Code | All checks pass on a clean Windows PC |
| **3. Preview release** | Signed installer, updates, notices, website page, **Open in** from haskone | A small group uses it through four upstream updates |
| **4. Release** | Fixes from the preview, guide, then Linux and macOS with the [rest of haskone](multi-os.md) | The owner approves the release |

Build the IDE only if all of these hold:

- The Eclipse Foundation has confirmed that our use is allowed at a price we accept.
- Moving to a new upstream release is mostly automatic, and a security fix can be out within 3 days.
- People use the extension and ask for more than it can do in their own editor.
- Code signing works for haskone.

**Step 0 on 2026-12-31:** the editor builds in 19 minutes, starts under haskone's name and logo, and installs extensions from Open VSX with their signatures checked. It takes 1.3 to 1.5 GB of memory with a small folder, and starts in 8 to 17 seconds.

**Step 0 on 2027-01-01:** without source maps and Copilot's program it takes 692 MB on disk, down from 1.3 GB. All extensions of the table that were tried load, except Go, which was tried on a PC without Go. Debugging Node.js and PHP works. A fresh start contacts one address: Open VSX's list of harmful extensions. Still open: Go, the page panel, the comparison with VSCodium and the move to the next upstream version. Details are in the editor project's own notes (`code.md`).

## Upkeep

This is the real price of the IDE, and it does not end.

- VS Code has had a stable release [every week since March 2026](https://thenewstack.io/vs-code-ai-copilot/). The plan is one update a month, and security fixes within 3 days.
- A scheduled build tries each upstream release and reports which changes no longer fit.
- Electron and Node.js come with the base, so late updates leave known browser security holes open.
- If security fixes cannot be kept up, the IDE should be withdrawn, with the extension as the way forward.

## Release and updates

- **Installer:** per user, no administrator rights. Until it is signed, Windows warns about it.
- **Updates:** the preview is updated by haskone, through a list like Studio's `studio/latest.json` with SHA-256 checks. A built-in updater comes with the release.
- **Signing keys** are made and kept by the maintainer only.
- **Builds** run on GitHub Actions once the project has a public repository.

## Checks

- Tests for the changes, the `contoso` brand and the extension's logic.
- A run of the built program: open a project, install an extension from Open VSX, debug PHP and Node.js, pick an element, get an answer through haskone AI.
- A network check: a fresh start contacts only the addresses listed in the privacy policy.
- No key, path or raw error in logs.
- Start time and memory against VSCodium of the same version. More than 10% worse counts as a bug.

## Decisions for the owner

| Question | Suggestion |
| --- | --- |
| Free or paid? | Free and open source. Decide this first: it settles the Open VSX question |
| Name | **hask Code** (decided 2027-01-01; the trial was called haskone Code). It has the `</>` mark and icon that Studio had |
| One program or two? | Two at first. Merge only if people use the page panel instead of Studio |
| Where does the project live? | A new folder and repository beside Studio's, created only after the owner agrees |

License points for the legal team are in [LICENSES.md](LICENSES.md#full-ide-edition-with-open-vsx-planned-2026-12-30).
