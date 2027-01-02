# Studio

Studio is a feature of haskone (decided 2027-01-01; until then it was the separate product "haskone Studio", which is still the name of its program file and folders, so nothing has to move). It is the house editor: a visual editor that shows a project's running app next to a chat with the user's own coding agent. It is a changed copy of [Gui](https://github.com/brijr/gui) by Bridger Tower (Apache-2.0), with haskone's name, logo and colours.

Since 2026-12-27 the Studio is its own project, `haskone-studio`, beside this repository. Its build, its changes to Gui, its checks, its publishing and its own documentation (studio.md in its docs folder) are kept in that project. Until then they were this repository's `studio/` folder. What stays here is how haskone finds, opens and installs the Studio.

## Brand

Studio shows haskone's own logo and icon; the `</>` mark it had went to hask Code on 2027-01-01. It takes its name, logo, icon and accent from `brands/<brand>/` and `resources/theme.json`. Its project keeps copies of them. When they change here (`node scripts/icons.mjs <brand>`, a new `theme.json`), copy `brand.json`, `logo.svg`, `theme.json`, `icons/` and `resources/theme.json` to the Studio project and rebuild it.

## Finding the Studio

`haskone_core::gui::usual_places` looks for the Studio in this order, and the first found wins:

1. `Studio\` beside the running program.
2. `%LOCALAPPDATA%\Programs\haskone Studio\`, where the download on request puts it.
3. In a development build only: the Studio project's build beside this repository (`<stem>-studio\target\app` or `next`, the newer).
4. An installed Gui, which gets the folder alone.

## Opening a running site

`haskone-dev studio <site>` gives the Studio the folder and the site's address (`crates/haskone-cli/src/gui.rs`), and starts the stack in the background when it is not running:

```text
"haskone Studio.exe" [--site=<address>] [--ai-port=<port>] <project folder>
```

The Studio shows the address as soon as a web server answers there, and starts nothing of the project's own. It takes only an `http` or `https` address on `localhost` or a name under it, never a command. A running Studio opens the folder in its own window, or shows its tab.

## Downloading on request

There is one installer, haskone's. **Get Studio** on the Localhost page and the Welcome page runs `haskone-dev install studio --open <site>` (`crates/haskone-cli/src/studio.rs`), which writes its progress to `run/install-studio.json` and opens the site at the end. haskone Lite installs it the same way. Both use `haskone_core::studio_install`, which reads `studio/latest.json` from the brand's website:

```json
{
  "version": "0.1.0",
  "downloads": {
    "windows-x64": {
      "url": "https://…/haskone-studio-0.1.0-windows-x64.zip",
      "sha256": "<lowercase hex>",
      "entry": "haskone Studio/haskone Studio.exe"
    }
  }
}
```

Each download is in the version catalog's form: HTTPS addresses only (`mirrors` may add more), the archive's SHA-256, and the program's path inside it. The archive is checked before it is unpacked, unpacked beside the install folder, and moved into `%LOCALAPPDATA%\Programs\haskone Studio\` only when the program is there; the one before steps aside and comes back if the move fails. A running Studio cannot be replaced: the install says to close it.

The Studio project's `scripts/publish.mjs` makes the archive and the list. With `--website <folder>`, given this repository's `website/public`, it writes `website/public/studio/latest.json`, which is committed and deployed with the site. The archive goes in a GitHub release, because it is larger than the website's 25 MiB file limit. The rules for the list are tested on both sides: `studio_install::parse` here, and `tests/publish.test.mjs` there.
