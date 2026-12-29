# Repository History and Argus Merges

haskone's public history starts with a single commit holding the project as it stood on 2026-12-29. The history before it, from Argus's first commit to haskone's merge of Argus 0.9.2 and its own work since the fork, is not in the public repository:

- Argus's own history is in its repository, [github.com/Ray-lea/Argus](https://github.com/Ray-lea/Argus).
- The maintainer's clone keeps the complete history in the local branch `archive/full-history`. It is never pushed.

Credit and license notices do not depend on the history: they are in `README.md`, `LICENSE`, `THIRD-PARTY-NOTICES.txt`, `changelog/argus/` and the app's About page.

## Seeing the Full History Locally

A local replacement joins the public starting commit to the archived history, so that `git log`, `git blame` and merges see everything:

```bash
git replace --graft <starting commit> archive/full-history
```

Replacement references stay in this clone: `git push` does not send them, and pushing does not send the archived commits. To push safely, set `GIT_NO_REPLACE_OBJECTS=1` for the push command.

## Merging a Newer Argus

A merge commit with Argus as its parent would push Argus's whole history again. Bring each Argus version in as one ordinary commit instead:

1. Fetch Argus: `git fetch upstream` (its tags arrive under `argus/`; see [haskone's Own Numbers](release.md#haskones-own-numbers)).
2. With the replacement above in place, run `git merge --squash argus/vX.Y.Z`. Git finds the common base through the archived history.
3. Resolve conflicts, then commit with a message such as `chore: merge Argus X.Y.Z`. The commit has one parent, so the push sends only it.
4. Replace the files in `changelog/argus/` with Argus's and name the Argus version in the changelog entry.

Record the Argus version merged last below, so the next merge knows where it starts.

| Argus version merged last | Argus commit |
| --- | --- |
| 0.9.2 | `44461ebd` (`chore(release): v0.9.2`) |
