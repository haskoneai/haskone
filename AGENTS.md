# AGENTS.md

Rules and lessons for AI agents working in this repository. Human-facing documentation is in `README.md` and `docs/` (index: `docs/README.md`) and is not repeated here. This file holds only rules that apply everywhere. Before changing files in the directories below, read that directory's AGENTS.md:

- `crates/argus-core/AGENTS.md`: collection layer
- `crates/argus-app/AGENTS.md`: launching programs with normal privileges, download proxy presets
- `src-gpui/AGENTS.md`: native host, windows and UI
- `vendor/AGENTS.md`: patches to and upgrades of the vendored GPUI
- `tools/window-probe/AGENTS.md`: how to launch test instances, step files, mock snapshots, measurement scenarios and performance measurement
- `scripts/AGENTS.md`: how to write scripts and how to verify release scripts
- `changelog/AGENTS.md`: changelog content, translations and format; required reading before releasing or editing the changelog
- `.github/AGENTS.md`: workflow triggers, action versions and release tags
- `packaging/AGENTS.md`: installer UI text and testing
- `docs/AGENTS.md`: documentation organization, writing, and the sync rules for the Chinese translation `docs-zh/`
- `website/AGENTS.md`: website design and browser review

## Project

haskone (named Yankhara until 2026-12-24, when its crates, command, settings file and identifier were renamed too; code that reads the earlier names is upgrade compatibility) is a fork of the Argus Windows task manager: a Rust collection layer `argus-core` (native NT APIs, no WMI) plus a native GPUI Kit UI and host. It adds a local web stack (Apache or Nginx, PHP, MariaDB or MySQL) run by the `haskone-dev` command (`crates/haskone-cli`, `crates/haskone-core`, `crates/haskone-platform`) and shown on the app's Localhost page. The internal `argus-*` crate names stay, so upstream merges stay easy. The goal is smooth, good-looking, modern and information-rich. Treat stutter and performance regressions as bugs. For progress, see `docs/roadmap.md`; haskone's own plans are in `docs/project/` (start with `phase-1-plan.md` and `dev-stack.md`).

## Hard constraints

- **Get the user's consent first** before adding any capability that needs administrator rights, a kernel driver or a privileged service. Read hardware data that needs privileged or kernel access only through the existing privileged service and the fixed PawnIO modules. Within the existing privilege and driver boundaries, you may use directly any data that can be obtained reliably and has a clear source, and any data that third-party open-source repositories already have or that analysis has confirmed.
- Before starting, look at `git status` and `git diff`: identify uncommitted changes by other people or other agents and do not silently overwrite them. If you need to replace them, first save the original changes as a patch and say so in your reply. If a build fails on symbols you did not touch, retry later or build in a separate worktree.
- Choose evidence that fits the problem: verify functional bugs with a reproduction, logs or tests; base performance conclusions on measurements; check window visual problems against the actual image with a window capture (see `docs/design/window.md`). Check docs, comments and static text within the scope given below.
- Do not elevate on the dev machine yourself. For code that needs an administrator environment, first verify the key assumptions with an equivalent experiment under normal privileges, then test it for real in a disposable environment (the nightly runner or the lab VM `scripts/lab-vm.mjs`; no separate consent needed; for environment boundaries see `docs/development/environment.md`), and state in your reply which parts are still untested for real.
- For every breaking change (no longer reading an old format, removing compatibility code, removing a feature), get the user's consent first and explain the benefit and the maintenance burden (one consent covers only that item). By default keep existing data and behavior working. Code that reads or migrates data from version 0.5 and later is upgrade compatibility; do not clean it up as legacy code.
- Push, tag and release only when the user explicitly asks. Change the version number only through `pnpm release`; do not edit version files by hand. Pushing a `v*` tag is an official release.
- Do not replace the update public key in `resources/app.json` (`updater.pubkey`), disable version signature verification, or read or ask for private keys. Only the maintainer adjusts the post-quantum public keys `updater.pqPubkeys` and `pqRequired`, following `docs/development/release.md#post-quantum-signatures`. Test signing uses temporary keys only, in a disposable clone (details in `docs/development/release.md#update-signing-keys`).
- Do not run a packaged installer on the dev machine: it overwrites the uninstall entry and shortcuts of the installed Argus.

## Do not disturb the desktop in use

Someone is usually using the dev machine at the same time.

- Do not bring windows to the foreground or steal focus, and do not capture the whole desktop or record it with Desktop Duplication. Use only Windows.Graphics.Capture to capture Argus's own windows.
- Launch test instances with the existing scripts (`ui-shots`, `ui-steps`, `ui-smoke`, `perf-native`, etc.). They run with a separate identifier `--test --identifier dev.argus.taskmanager.test.<label>`, behind other windows (not activated), and clean up automatically. Without a different identifier they conflict with the installed Argus. For your own launch code or for verifying system focus (which must be done on a separate desktop), follow `tools/window-probe/AGENTS.md`. Do not automatically trigger activation paths such as relaunch, hotkeys, the tray or Task Manager replacement on the desktop in use.
- An occasional window popping up is acceptable; a series of them is not. For operations that may show UI, try once to confirm they are quiet before repeating them, and clean up temporary entries. Do not change real system settings on the machine; use temporary entries for tests and clean them up.
- Leave alone the dev instance the developer started (`start.bat` and its watcher process); you can edit source files directly and let it rebuild automatically. When a change touches several files or cannot compile partway through, pause automatic rebuilds before starting with `node scripts/dev-hold.mjs on <reason>` and lift the pause with `off` when done (usage in `docs/development/README.md#pausing-automatic-rebuilds`). Before finishing, confirm the pause has been lifted.
- Close instances you started as soon as you are done with them. Use only isolated identifiers for test control.

## Builds and UI checks

- Check the UI with a dev build (`cargo build -p argus --bin argus`). Use a quick build (`node scripts/build.mjs --quick`) when you need release behavior or a first performance test. Use a release build (`node scripts/build.mjs`; all configurations and build times in `docs/development/build.md`) for final performance measurements and before delivery.
- Use `ui-shots.mjs`, `ui-steps.mjs` and `compare-shots.mjs` for screenshots, steps and comparisons (usage in `docs/development/gpui/verification.md`, interpretation in `tools/window-probe/AGENTS.md`).
- `start.bat check` (that is, `pnpm check`) is the full check entry point (steps in `docs/development/README.md`). In some sandboxes, run `start.bat` by its absolute path.
- Do not casually change the linker, the toolchain or `RUSTFLAGS` (this invalidates the dependency cache). After adding, removing or upgrading dependencies, run `node scripts/notices.mjs` and commit `THIRD-PARTY-NOTICES.txt`.

## Verification scope and frequency

Choose the smallest verification that is sufficient for the actual impact of the change. Run it once, together, after a batch of changes has settled.

| Change | Default verification scope |
| --- | --- |
| Docs, `AGENTS.md`, comments | Check the diff, the facts, and the links added or changed this time; no build, code tests or screenshots needed |
| `locales/` UI text, resource configuration | Format and structure check of the affected files; run `pnpm i18n` when translation keys or placeholders are involved; when layout is affected, look only at the relevant UI |
| Local Rust logic | Format check of the affected crate; choose a compile check, Clippy or a dev build as needed, and run the tests for the affected logic |
| Static UI styles, layout, number formats | Reuse or produce a dev build and check the affected screens and edge cases; add tests for actual logic changes |
| Node scripts | Syntax check of the affected script and its test files; release scripts also follow the isolated verification requirements in `scripts/AGENTS.md` |
| Website | Follow `website/AGENTS.md`; verify only the affected pages and interactions |

- `pnpm verify <files you changed…>` runs the automated checks according to the table above (usage in `docs/development/README.md#running-checks-by-changed-files`; in a shared workspace, pass file names so that other people's changes are not pulled in). When adding a step file or a page module, register the mapping in `scripts/lib/verify.mjs`.
- Reuse existing check results. If later changes touch only docs, comments or commit messages, do not rerun code checks. After a failure or new changes, rerun only the affected items. Choose between a compile check, Clippy and a dev build by purpose; do not run them all one after another.
- Run the full check only when the user explicitly asks, or for broad changes to public interfaces, data formats, dependencies or the build chain. Before a release, do not run a separate full check locally or in CI: after a tag is pushed, `release.yml` runs `check.yml` first (see `docs/development/release.md#checks-in-the-release-workflow`). Once verification passes you can finish. In your reply, briefly state the verification done and any gaps directly related to this change.

## Commits

For conventions and process, see `docs/development/release.md#commit-messages`. For releases, the changelog and workflows, also see `changelog/AGENTS.md` and `.github/AGENTS.md`.

- After verification that fits the change, you may commit directly to the current branch.
- Use Conventional Commits (choose a type such as `fix`/`perf`/`docs` by the actual nature of the change; scope is `core`/`service`/`host`/`ui`, omitted for cross-module changes; for incompatible changes add `!` and a `BREAKING CHANGE:` footer). Before committing, self-check with `pnpm commitlint --message "<subject line>"`. The subject line describes the change in terms users can understand; the body gives the reason and impact. Do not include records of routine passing checks, the testing process, or notes about the agent's work.
- The environment does not support interactive `git add -p`. When a file needs to be staged in parts, or contains uncommitted changes by others, stage by hunk with `node scripts/stage-part.mjs <file> [hunk numbers,…]`, and check with `git diff --cached` before committing.
- The version numbers of history files, observation files and the privileged service IPC protocol change at most once since the last release tag. The dev scripts clear the old dev layout. Before changing them, follow `crates/argus-core/AGENTS.md#format-and-protocol-versions`.

## Logs and privacy

- Logs (`%LOCALAPPDATA%\<identifier>\logs\diagnostics\argus.log`) are attached to public bug reports: do not write process command lines, credentials, URL parameters, account names, file contents or unfiltered raw exception text into them. For paths and rate limiting, see `crates/argus-core/AGENTS.md#diagnostic-logs`.
- Content committed to the repository does not describe the developer's own machine or usage habits (no user names, user directories, installed software, or real serial numbers/MACs/IPs). Hardware specs of the verification environment may be written. Mock data uses fictitious values (Contoso, documentation-reserved address ranges, locally administered MACs).

## Performance measurement

When changing logic that affects ongoing overhead, such as frame scheduling, animation, drawing paths, caches or sampling rates, compare before and after with the window probe and `node scripts/perf-ab.mjs`. For static layout, font, number format and UI text changes, by default only check the screens. Before measuring, read `docs/development/performance.md` and `tools/window-probe/AGENTS.md`.

## Conventions

- Communicate with the user in the user's language. Write code comments in English.
- Put user-visible text in `locales/` (`node scripts/locale-keys.mjs add <UI text file>` syncs all languages). In the UI, use `theme::label` or `argus_core::tr!` (details in `docs/development/i18n.md`). Do not translate logs, panics or comments. Chinese UI text and docs follow the written-language and terminology conventions (see `docs-zh/development/docs-style.md`).
- Rust tests do not assert specific UI text and do not call `set_locale`. For the CI English 1024×768 limits, see `.github/AGENTS.md`; locally you can simulate them with `ARGUS_LOCALE=en-US cargo test --workspace`.
- When you change behavior, update the English source docs (`docs/`). The Chinese translation `docs-zh/` is not synced automatically in day-to-day work (see `docs/AGENTS.md`).
- Changing a settings or preference default needs no migration (`settings.json` stores only non-default values; group structs get `#[serde(default)]`). When saved values must change with an upgrade, append a step at the end of `MIGRATIONS` in `crates/argus-view-logic/src/prefs.rs`. Convert format or meaning changes where the value is read. `Settings::migrate` holds only idempotent fixes.
- Put new feature logic in its own module with tests, and split large files promptly. Do not add dependency cycles between the top-level modules of any crate (for how to break cycles, see `docs/development/README.md#module-dependency-cycles`).
- Launch programs with normal privileges from an administrator process only through `argus_app::tasks` (see `crates/argus-app/AGENTS.md`).

## Environment and tools

- The project builds with the MSVC toolchain. The repository directory has a `rustup override` set (`stable-x86_64-pc-windows-msvc`); do not change the global default toolchain or remove that override. In worktrees outside the repository, use `cargo +stable-x86_64-pc-windows-msvc`. When you need an isolated build, create a worktree in `target/worktrees/` with `node scripts/worktree.mjs add <name>`.
- `target/` holds only build and test output (it is emptied by `start.bat clean all`). Put design drafts in progress in `design.local/<topic>/`. Put finished investigations, raw data and deliverables in `archives.local/<date>/` and record them in its `README.txt` (both are ignored by `*.local`).
- Cargo decides what to recompile by file timestamps: when restoring a file, write it or update its timestamp; do not overwrite it while keeping the old timestamp.
- Windows PowerShell 5.1 strips double quotes from arguments passed to native programs (write JS to a file and pass the path). `.ps1` files containing Chinese must be saved as UTF-8 with BOM.
- Change source files with the edit tools (for large files, search for line numbers first and read in sections before editing). Do not write node or shell scripts that replace text at anchors (mismatched quotes or whitespace easily cause half-written changes; use a script only for mechanical replacements across many files where each anchor must match exactly once). In Git Bash, do not use `node -e`, `sed` or a heredoc to write text containing backticks, `$` or backslashes, or long text (write a file first, then run it). Write paths passed to node as `C:/…` (not `/c/…`), and do not run `python -` (it blocks waiting for standard input).
- Git Bash rewrites arguments that start with `/` into paths (for example NSIS `/S`, `taskkill /PID`): run such Windows programs with PowerShell `Start-Process` or set `MSYS_NO_PATHCONV=1`.
