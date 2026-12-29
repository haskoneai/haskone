# Agent notes for vendored GPUI

The repository root rules apply here. For snapshot organization, the patch script, the `vendor-upstream` branch and the full upgrade process, see `docs/development/gpui/vendor.md`. This file only lists prohibitions agents tend to get wrong and the checks they must do.

## Changing patches

- When you change vendored code, update the matching `ARGUS-PATCHES.md`. When upstream already implements a patched capability, switch to the upstream implementation and delete the local patch and its record.
- Put new local logic in separate files (declared with `#[path]` under `gpui_platform_windows/src` and `gpui_renderer_d3d11/src`, or as `argus_*.rs` under `gpui/src`); upstream files only keep the hook points. Renderer patches that the platform layer calls are `pub`, and the platform layer's crate root brings them in with `pub(crate) use`; the renderer never depends on the platform layer. Moving code out of a patch is a pure move (change nothing except visibility and imports, and check it verbatim). Afterwards, run `node scripts/vendor-patches.mjs stat` to check that the patch size in upstream files (`M`) has not grown needlessly.
- `gpui`'s own tests need development dependencies and cannot run in this workspace, so write tests that verify vendored behavior on the `src-gpui` side; `cargo test -p gpui_platform_windows -p gpui_renderer_d3d11 --lib` can be run directly.
- After changing view caching, replay, hover or tip painting, run `cargo test -p argus --test view_replay`, `node scripts/ui-smoke.mjs <identifier>` (`--interactions`, `--snapshots`, `--retained --require-chart-layers`; for the last one also add `--opaque-window` to cover the solid-window subpixel path; when changing overlays or `plan` in `chart_foreground.rs`, add `--hover-retained` for both window kinds as well) and the affected step files. Check whether icon motion and tips are still painted every frame after they finish or hide. When the frame count drops, first confirm which content is no longer painted before calling it a saving.
- Extending view replay exposes leftover state that upstream masks with frequent repaints. Get one independent read-only review before merging such changes.
- When changing or upgrading `Div`, `Interactivity`, `TextLayout` or the component library's table rows, also check `src-gpui/src/frontend/{plain.rs,tables/cell_text.rs,tables/body.rs}` and run `node scripts/ui-steps.mjs table-rows` (see `src-gpui/AGENTS.md`).

## Upgrading upstream

- Upgrade in a worktree under `target/worktrees/`, not in the main working tree (to avoid triggering repeated rebuilds by the dev scripts). Merge with `node scripts/vendor-patches.mjs upgrade <new version>`; do not take packages from the registry cache by hand.
- Keep `vendor-upstream` local only; do not push it. When the branch or a version is missing, run `vendor-patches.mjs init` or `import <version>`.
- Do not resolve conflicts hunk by hunk in files that upstream rewrote wholesale: start from the new file and redo the changes against `ARGUS-PATCHES.md` and the old patch.
- `windows` 0.62 and the workspace's 0.101 temporarily coexist as two copies: write patches in the 0.62 style and do not pass `windows` types between the two. After upgrading, check the number of dependency copies as described in `docs/development/gpui/vendor.md#verifying-an-upgrade` and run `node scripts/notices.mjs`.
