# Agent notes for the changelog

The rules in the repository root apply. What entries to include, language formatting, credits and release steps are defined by `docs/development/release.md#changelog-content`; this file lists only the steps agents tend to miss.

- `changelog/<locale>.md` is haskone's own changelog, from 0.1.0. `changelog/argus/` is Argus's, kept for credit: do not add haskone entries there, and do not take Argus's entries over into haskone's files; summarize a merge in one entry.
- Products that ship inside haskone (hask) get their website changelog from the entries labelled with their exact name, such as `**hask**`. Give a change to one of them its own entry with that label, untranslated, in every language; otherwise it shows only on haskone's changelog. Studio is a part of haskone without a changelog page; label its entries `**Studio**`.
- When writing entries in advance, do not add comparison links (they return 404 before the tag is pushed); `pnpm release` fills in the version heading. Before pushing the tag, complete the translations for all languages. In tagged entries, use full-width or half-width colons according to the language.
- `pnpm release` does not generate drafts for `refactor`, `build` or `chore`: major dependency upgrades that ship with the app (listed under "Other") and performance improvements from refactoring (listed under "Performance") must be written by hand from `git log` when drafting.
- For entries by external contributors, check the GitHub user name with `gh pr list --state merged` (the commit author name may differ). Do not credit the maintainer's own PRs.
- When release preparation involves a large change surface, hand it to an independent read-only review, and put the review report and fix records in `archives.local/<date>/`.
