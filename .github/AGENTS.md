# Agent notes for workflows

The rules in the repository root apply. For triggers and the release process, see `docs/development/release.md`.

- Do not add push-triggered checks to CI. Keep only one scheduled workflow, `workflows/nightly.yml`, and add periodic checks to it. Rust uses the stable toolchain ("nightly" only means it runs every night).
- The nightly runner is a disposable environment running as administrator with UAC off (for the `ARGUS_DISPOSABLE_MACHINE=1` gate, see `docs/development/environment.md`). The installer, the privileged service and real-machine tests run there. Register each new `#[ignore]` real-machine test by its full path in `scripts/lib/live-tests.mjs` (tests that are only invoked as subprocesses are not registered), and update the entries after moving modules.
- When nightly fails, first look at `report.json`, `summary.json` and the logs in the artifacts (kept for 7 days), then change scripts.
- `workflows/check.yml` splits `pnpm check` into separate steps; when you change either side, update the other to match.
- Pin actions in workflows to a commit SHA with the version number in a comment at the end of the line. To upgrade, resolve the SHA with `gh api repos/<owner>/<repo>/git/ref/tags/<tag>` (annotated tags need one more level of resolution); do not change them back to version tags.
- Steps that call Windows programs with `/` arguments (such as NSIS `/S`, `/D=…`) must use `shell: pwsh`.
- Windows runners are English systems with a default resolution of 1024×768: tests do not assert specific UI text and do not request a larger real window (the nightly UI check first raises the resolution to 1920×1080 with `Set-DisplayResolution`). On runners, WGC capture of test windows returns `E_INVALIDARG`, so static screenshots use `PrintWindow` instead and recording is skipped. On `windows-2022`, EcoQoS query/set returning a parameter error only logs an event and does not abort.
- Runners use software rendering (WARP), so tables show a color difference of at most 2 after scrolling; nightly step files run with `--parity-tolerance 2`.
- `cargo test` stops at the first failing test binary: after a fix, the whole command must pass before the remaining tests count as verified.
- If the release workflow fails before "Publish release", you may, with the user's consent, fix it and re-release by overwriting that tag. Before overwriting, confirm with `gh release view <tag>` that nothing was published. Published tags must not be moved or deleted, and `main` must not be force-pushed for this.
