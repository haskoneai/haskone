# Branding and theming

Status: design, 2026-12-19. Part of milestone M0 ([phase-1-plan.md](phase-1-plan.md)).

haskone separates **branding** (who the product is) from **theming** (how it looks). Neither is hard-coded: both come from data files, so the name, logo, links and colors can change without code changes, and forks can ship their own brand.

## Why they are handled differently

| | Branding | Theming |
| --- | --- | --- |
| Contents | Name, identifier, publisher, logos and icons, website and community links, update addresses and signing keys | Colors, accent, fonts, sizes, corner radii, motion |
| When chosen | **At build time**, by selecting a brand folder | **At run time**, by the user, live |
| Why | The identity is built into the signed executable, installer and Windows resources. A brand that could be swapped at run time would let anyone redirect updates to their own server and key | Themes contain only looks. A bad theme can make the app ugly but cannot change what it does |

## Where things live now

In Argus, the name, identifier, publisher, links and icons were spread over `resources/app.json`, `resources/icons/` and constants in code. In haskone, the brand folder is the only source:

| Source | Holds | Read by |
| --- | --- | --- |
| `brands/<brand>/brand.json` | Name, identifier, executable, publisher, copyright, tagline, links, community, logo colours, update feeds and keys | `haskone-brand` (Rust), `scripts/lib/brand.mjs` (Node), `website/src/lib/brand.ts` (website) |
| `brands/<brand>/logo.svg`, `icons/`, `dots.txt` | The mark, the generated `icon.ico` and `32x32.png`, the About page's dot mark | The same three readers |
| `brands/<brand>/theme.json` (optional) | The brand's colours, laid over the product theme | `haskone-brand` (`THEME_JSON`) |
| [resources/app.json](../../resources/app.json) | Only `version` (owned by `pnpm release`), `window` and `updater` | `argus-app` config, `scripts/bundle.mjs` |
| [resources/theme.json](../../resources/theme.json) | The product theme: palettes, fonts, layout sizes | `src-gpui/src/frontend/theme.rs` |

`resources/icons/` no longer exists. A test in `haskone-brand` (and `scripts/tests/brand.test.mjs`) fails if `app.json` gains an identity key again, so a second copy cannot drift from the brand.

## Branding design

A brand is chosen when haskone is built; it cannot be switched while the app runs.

### Brand folders

```text
brands/
  haskone/             the default brand
    brand.json
    logo.svg
    icons/                icon.ico, 32x32.png (from scripts/icons.mjs), optional pixel masters logo-<n>.svg
    dots.txt              the mark the About page's 10 × 10 dot lattice draws before it turns into the CPU chart
    theme.json            the brand's default theme (optional; falls back to resources/theme.json)
  <your-fork>/            the same layout
```

haskone's mark is the **swept tile** (since 2026-12-26): a square with one big round corner at the top right and small ones elsewhere, in a gradient from indigo at the top left to teal at the foot right, holding a white lowercase h whose wide, round arch echoes the big corner. The animated avatar, hask, is the same tile with eyes and a mouth in place of the h. Files outside the running app (the app and installer icons, the taskbar, the website's header) keep the still mark in the day's colours. Inside the app and on the website the mark comes alive (`src-gpui/src/frontend/face.rs`, `website/src/components/landing/Avatar.tsx`): on the About page, on the welcome screen and in the website's headline, three bars rise like live readings, the middle one falls while the arch joins the other two into the h, and the h turns into hask's face. The title bar's mark turns into the face and blinks while pointed at. Inside the app, the mark's gradient follows the time of day, on the still marks too (the title bar, the About page's website card, the tray card, menus; `widgets::logo` swaps the gradient of the brand's SVG, re-rasterized at most every 15 minutes): the day's colours from 9:00 to 17:00, the dawn, dusk and night gradients around them, blended over two hours, and a little lighter in dark mode. Before 2026-12-26 the mark was a dotted lowercase h on a deep indigo tile, which read too much like Argus's dotted chart. `logo.svg` and a master for each icon size, with the h's stroke thicker at small sizes, are drawn by `node scripts/mark.mjs` (see [build.md](../development/build.md#icon-sources)).

`brand.json` holds every user-visible identity value:

```json
{
  "productName": "haskone",
  "shortName": "haskone",
  "aiName": "hask",
  "identifier": "dev.haskone.app",
  "executable": "haskone",
  "publisher": "haskone contributors",
  "copyright": "© 2026 haskone contributors. Based on Argus, © 2026 Argus contributors.",
  "homepage": "https://hask.one",
  "repository": "",
  "contactEmail": "",
  "tagline": "Your PC, your local server and your AI tools, in one fast app.",
  "upstream": { "name": "Argus", "repository": "https://github.com/Ray-lea/Argus" },
  "logoColors": {
    "tile": "#1d1b4d", "tileTop": "#2c2a72", "tileFoot": "#121230",
    "dotsTop": "#8a8aff", "dotsFoot": "#2ed3e0", "dotsFootLight": "#0e95a3"
  },
  "community": [
    { "id": "discord", "title": "Discord", "url": "https://discord.gg/..." }
  ],
  "updates": {
    "feeds": [],
    "downloads": [],
    "pubkey": "",
    "pqPubkeys": [],
    "pqRequired": false
  }
}
```

- `community` is a list: a brand shows as many links as it has, including none. Argus's fixed QQ/Discord/Telegram trio becomes optional.
- **Empty `updates.pubkey` turns updates off**: every update then fails its signature check, so an unsigned or foreign update can never install. Builds use this until haskone has its own signing keys.

### How a brand is selected

- The build reads `HASKONE_BRAND` (default `haskone`). The `haskone-brand` crate's build script validates `brands/<brand>/brand.json` and generates constants, so the Rust code reads `haskone_brand::PRODUCT_NAME`, `haskone_brand::IDENTIFIER` and so on rather than literals. An invalid brand stops the build with a list of every problem; unknown fields are refused, so a misspelt key is caught.
- To build another brand, set the variable before building, for example `HASKONE_BRAND=my-fork cargo build -p argus --bin argus`. Brand folder names use lowercase letters, digits and hyphens.

The loader checks each field:

| Field | Rule |
| --- | --- |
| `productName`, `shortName`, `publisher`, `copyright`, `tagline`, `description`, `upstream.name` | Not empty, no control characters or surrounding spaces, within a length limit |
| `identifier` | Reverse-DNS name (`dev.haskone.app`); it names folders, pipes and mutexes |
| `executable`, `aiName` | Lowercase letters, digits, `-` and `_` |
| `homepage`, `repository` | Empty, or an `https://` address |
| `upstream.repository`, `community[].url`, `updates.feeds`, `updates.downloads` | `https://` addresses |
| `community[].id` | Unique, lowercase letters, digits, `-` and `_` |
| `logo` | A file name inside the brand folder, which must exist |
| `logoColors` | Six `#rrggbb` colours: `tile`, `tileTop`, `tileFoot`, `dotsTop`, `dotsFoot`, `dotsFootLight` |
| `contactEmail` | Empty, or an address |
| `updates.pqRequired` | Needs at least one key in `updates.pqPubkeys` |

- Installer scripts (`packaging/`, `scripts/bundle.mjs`), the Windows executable resources and the website read the same `brand.json`.
- Executable, service and folder names derive from `executable` and `identifier`, so haskone installs and runs alongside an installed Argus without clashing.

### Derived runtime names

Every name that exists on a machine, or that one component checks against another, is built from the brand at compile time. `haskone-brand` generates literal macros, and call sites build constants with `concat!`, for example `concat!(haskone_brand::token!(), "Privileged")`.

| Macro | haskone | Rule |
| --- | --- | --- |
| `product!()` | `haskone` | `productName` |
| `token!()` | `haskone` | `productName` reduced to ASCII letters and digits |
| `stem!()` | `haskone` | `executable` |
| `identifier!()` | `dev.haskone.app` | `identifier` |
| `ai_name!()` | `hask` | `aiName`: the name of the chat on the Intelligence page, `{aiName}` in the interface texts |
| `cli!()` | `haskone-dev` | `<stem>-dev`, the dev-stack command (also `haskone_core::CLI`) |
| `config_file!()` | `haskone.toml` | `<stem>.toml`, the stack settings file in the stack folder |

| What | Pattern | haskone |
| --- | --- | --- |
| Program | `<stem>.exe` (`haskone_brand::EXE`) | `haskone.exe` |
| Install folder (default) | `Program Files\<product>` | `Program Files\haskone` |
| Uninstall key | `HKLM\…\Uninstall\<product>` | `…\Uninstall\haskone` |
| Privileged service | `<token>Privileged`, development build `<token>PrivilegedDev` | `haskonePrivileged` |
| Service folder | `Program Files\<token> Privileged`, development `… Privileged Dev` | `Program Files\haskone Privileged` |
| Service program and its update copies | `<stem>-service.exe`, `<stem>-service.new.exe`, `<stem>-service.old.exe` | `haskone-service.exe` |
| Task Manager replacement | `<stem>-taskmgr-launcher.exe`, `<stem>-taskmgr-recover.exe`, `<stem>-taskmgr-ui.exe`, `<stem>-taskmgr-probe.exe` | `haskone-taskmgr-launcher.exe` |
| Administrator startup copies | `<stem>-admin.exe`, `<stem>-launcher.exe` | `haskone-admin.exe` |
| Pipes | `\\.\pipe\<token>.Privileged.v1` (`.Privileged.Dev.v1`), `<token>.Automation.…`, `<token>.Taskmgr.….foreground` | `\\.\pipe\haskone.Privileged.v1` |
| Events | `Local\<token>.Admin.…`, `Local\<token>.Taskmgr.…` | `Local\haskone.Admin.…` |
| Scheduled tasks | `<token>.<identifier>.<SID>` | `haskone.dev.haskone.app.S-1-5-…` |
| Window classes | `<token>TaskbarMonitor`, `<token>TaskbarMonitorControl`, `<token>WindowPickerOverlay` | `haskoneTaskbarMonitor` |
| Network trace session | `<token> Service Network` | `haskone Service Network` |
| Test identities | `<identifier>.test.<label>` | `dev.haskone.app.test.ui-shots` |
| Update installer | `<product>_<version>_<arch>-setup.exe` | `haskone_0.1.0_x64-setup.exe` |
| Dev-stack command | `<stem>-dev.exe`, installed next to the app | `haskone-dev.exe` |
| Stack settings | `<stem>.toml` in the stack folder | `haskone.toml` |
| AI provider entry | `<stem>` (Codex `[model_providers.<stem>]`, OpenCode `provider.<stem>`) | `haskone` |
| Generated-file mark | `Written by <product> on every start` | `Written by haskone on every start` |
| PHP database port variable | `HASKONE_DATABASE_PORT` (and the earlier `YANKHARA_DATABASE_PORT`, both set) | |
| Package ids | winget `<owner>.<token>` (owner from `repository`, else the stem), Scoop and Chocolatey `<stem>` | |

Names that Argus 0.5 and earlier left on disk (`<token> Sensor Setup`, `<token> Runtime`, `<stem>-taskmgr-ui-<GUID>.exe`, `<stem>-admin-<GUID>.exe`, `<stem>-service-*.exe`) are derived the same way. The migration code stays, but a haskone build never touches the files of an installed Argus, so the two products install side by side.

Side by side has one exception: only one program can replace Task Manager, because Windows has a single redirect entry for `taskmgr.exe`. Turning it on in one product replaces the other's setting.

### Colours

- `logoColors` holds the mark's six colours as `#rrggbb`: `tile` (the tile's middle colour, for flat uses), `tileTop` and `tileFoot` (the tile's gradient), and the About page dots' gradient from top to foot (`dotsTop`, `dotsFoot`; `dotsFootLight` is the foot colour on light backgrounds). `haskone-brand` checks them and exposes them as `LOGO_TILE`, `LOGO_TILE_TOP`, `LOGO_TILE_FOOT`, `LOGO_DOTS_TOP`, `LOGO_DOTS_FOOT` and `LOGO_DOTS_FOOT_LIGHT` (`0xRRGGBB`). Optional `dawnTop`, `dawnFoot`, `duskTop`, `duskFoot`, `nightTop` and `nightFoot` give the animated mark's gradient by time of day (exposed as `LOGO_DAWN_TOP` and so on; a brand that leaves them out keeps its day gradient around the clock). `scripts/mark.mjs`, hask's face and the website read them, so a new brand changes colours in one place and then runs `node scripts/mark.mjs` and `node scripts/icons.mjs <brand>`.
- `brands/<brand>/theme.json` is optional and uses the theme file format (see [Theme files](#theme-files)). The app lays it over `resources/theme.json` when it builds the built-in theme, so a brand can set its own accent or palette without touching the product theme. User theme files still apply on top.
- `ACCENT_LIGHT`, `ACCENT_DARK`, `ON_ACCENT_LIGHT` and `ON_ACCENT_DARK` give the accent the brand theme sets, else the product theme's (`#rrggbb`; each also as `0xRRGGBB` with an `_RGB` suffix). The pages the dev stack serves (the landing page, the AI dashboard, the AI sharing guest page), the tray icon, the taskbar picture in settings and haskone Studio take their accent from them.
- haskone's theme sets only the accent: the logo's indigo, `#5450e0` with white text in light mode and `#9d9bff` with `#14123d` text in dark mode (5.8:1 and 7.2:1). Before 2026-12-27 haskone used the product theme's Windows blue. Windows' own accent colour stands in only for the product theme's accent, so it applies to a brand without an accent and not to haskone; a user theme file that sets an accent still wins.

### Earlier names

The internal names were renamed from Yankhara to haskone on 2026-12-24 (crates `haskone-*`, command `haskone-dev`, settings file `haskone.toml`, identifier `dev.haskone.app`). Code that recognises what an earlier build left behind is upgrade compatibility and stays:

| Left behind | What haskone does |
| --- | --- |
| `yankhara.toml` in the stack folder | Renamed to `<stem>.toml` the first time the stack loads, if that file does not exist (`stack::adopt_earlier_config`) |
| The stack pointer or `dev` folder under `%LOCALAPPDATA%\dev.yankhara.app…` | Found when the current data folder has none, and the pointer copied over (`location::find`). App settings and history in the earlier folder are not carried over |
| `YANKHARA_DEV_ROOT` | Read when `HASKONE_DEV_ROOT` is not set |
| AI tool entries named `yankhara` | Counted as connected, and removed on disconnect (`ai_connect::PROVIDERS`) |
| Files marked `Written by Yankhara on every start` | Still recognised as generated and overwritten (`tools::EARLIER_MARKS`) |
| The `BEGIN Yankhara` block in the hosts file | Replaced by the current block (`hosts::EARLIER_OWNERS`) |
| `getenv('YANKHARA_DATABASE_PORT')` in the default start page | Kept byte for byte: the start page is replaced only when it still matches what an earlier build wrote. Both variables are set |

### Releases, packages and installer

- `scripts/brand-env.mjs` prints `PRODUCT`, `STEM` and `PUBLISHER` for `$GITHUB_ENV`. The release and package workflows run it in their version step and name every file, artifact and install check from those variables, never from a fixed product.
- `scripts/lib/packages.mjs` builds the winget, Scoop and Chocolatey manifests from `repository`, `homepage`, `publisher` and the stem. `scripts/tests/packages.test.mjs` runs with `HASKONE_BRAND=contoso`, so a hard-coded haskone value fails the test.
- `scripts/bundle.mjs` gives the installer the product name, publisher, identifier, copyright, homepage and tagline, and the dev-stack command's name (`CLIBINARYNAME`, `<stem>-dev`). The installer's tagline comes from `tagline`, not from a locale key.

### What stays Argus

Internal names that users never see stay as they are: crate names (`argus-core`, `argus-app`, ...), Rust modules, log targets such as `argus::graphics`, code comments, command-line switches between the program's own parts (`--argus-…`), environment variables (`ARGUS_…`), Cargo's build output (`target/…/argus.exe`, which packaging installs as `<stem>.exe`), the tray icon's hashing salt (changing it would reset everyone's tray icon position), and in-process event names. This keeps merging fixes from upstream Argus practical. The AGPL copyright notices of the Argus contributors stay everywhere they appear.

## Theming design

Themes, unlike brands, are files the app reads while it runs, and the user can switch between them.

### Theme files

A theme is a JSON file in the same format as `resources/theme.json`, holding only looks:

- `light` and `dark` palettes (a theme may provide one or both)
- accent color, fonts, font size and line height
- layout sizes and corner radii, within safe limits
- motion strength (`resources/motion.json` keys)

### Where themes come from

1. **Built-in:** the brand's default theme plus a few bundled ones (for example high contrast).
2. **User themes:** `.json` files in the `themes` folder in haskone's settings directory. Settings → Appearance lists them, with "Open themes folder".
3. **Imported:** a theme file dropped on the window, or opened with haskone.

### Rules

- **Live switching.** Changing theme or editing the active theme file repaints the app at once, without a restart.
- **Partial themes.** A theme may set only a few values. Everything else comes from the built-in default, so themes keep working when new keys are added.
- **Validation with fallback.** Colors must parse, sizes must be in range, and text must keep a minimum contrast against its background (WCAG AA, 4.5:1 for body text). An invalid value is skipped and reported in the theme list, never a crash.
- **No code.** Themes contain no scripts, URLs or file paths, so a shared theme file cannot do anything harmful.
- **System settings win** where Windows requires it: high-contrast mode and "reduce motion" override the theme.

## Website

The website (`website/`) reads `brands/<brand>/brand.json` through `website/src/lib/brand.ts` for the name, tagline, copyright, publisher, logos, links, contact address, community and default colors, and uses the same theme palettes. `website/src/lib/site.ts` exports the site's `origin` (from `homepage`) and `repo` (from `repository`; cards and links that need it are hidden while it is empty). The app replica on the home page shows the brand's program name (`appExe`), install path (`appPath`), publisher and identifier. One brand change therefore updates the app, the installer and the site together.

## Changing the brand: checklist

1. Edit `brands/<brand>/brand.json` (or copy a brand folder to start a new one; for another brand, build with `HASKONE_BRAND=<brand>`).
2. If the mark or its colours changed: `node scripts/mark.mjs`, then `node scripts/icons.mjs <brand>`.
3. Optionally add `brands/<brand>/theme.json` for the brand's accent and palette.
4. Build. `haskone-brand` refuses an invalid brand and lists every problem.
5. Nothing else needs editing: locale text uses `{product}` and `{stem}`, Rust uses the generated constants and macros, and scripts, workflows and the website read the same file. Changing `identifier`, `executable` or the name's token after a release is a breaking change (see `AGENTS.md`): installed copies keep their folders, service and settings under the old names.

## Brand and product management (later)

The user plans several products and apps under haskone (decided 2026-12-24: plan it, build it after phase 1). Brands stay build-time: an installed app takes its name, identifier, icons and service names from the build that made it, so management edits brand folders and website content that later builds read. It never changes installed copies or release settings.

**Step 1: Brand Studio (phase 2).** A page on the website's local dev server only (`pnpm site:dev`, `localhost`), never deployed:

- A list of the brand folders in `brands/`, one per product, with a form for `brand.json` (name, short name, publisher, homepage, GitHub organization and repository, description, colors). The form checks values as you type, using the rules the build uses (`haskone-brand`, `scripts/lib/brand.mjs`).
- The mark drawn from the form (today's `scripts/mark.mjs` and `icons.mjs`, one press), with previews of the app's title bar and About dots, the landing page and the AI dashboard, in light and dark.
- A new product starts as a copy of an existing brand folder with a new identifier and token. The page warns that the identifier, executable and token cannot change after a release without the breaking-change consent described in `AGENTS.md`.
- Changes are files in the working tree, reviewed and committed through Git like any other change.

**Step 2: products and website content (phase 3).** A shared design for several products:

- Which brand folder builds which product.
- The website's product pages and per-product docs.
- Where each product's releases live (its own repository in the GitHub organization github.com/haskoneai).

Website text stays Markdown in the repository.

**Step 3: a hosted admin, only when needed.** Build one only when non-developers edit the website, or when the products gain accounts, licences or a store. It needs its own plan: sign-in and roles, audit, backups, and keeping it away from release signing keys (`docs/development/release.md`). A hosted CMS is the first option to weigh against a service of our own.

## M0 tasks

1. Create `brands/haskone/` from Argus's current files, with haskone's name and identifier, updates off, and no community links.
2. Add the build-time brand loader and move `app.json` readers to it. Remove `resources/app.json` once nothing reads it.
   - Done: the `haskone-brand` crate, the app's product name and identifier (`argus_app::config`), and the name, publisher and copyright in the Windows file properties of `argus.exe` and the service (`build-support/app-resource.rs`).
   - Done (2026-12-24): `resources/app.json` holds only `version` (owned by `pnpm release`), `window` and `updater`. The installer, the Node scripts and the test launchers read the identity from the brand, and a test in `haskone-brand` fails if `app.json` gains an identity key again.
   - Done (update-check cleanup): the updater takes its repository from `repository` and its mirror from the first `updates.feeds` and `updates.downloads` entries, never Argus's. Without a repository or a key, checks stay off with the existing "no public key" reason; the brand check refuses a key without a repository. The default download source is now **GitHub only**, so public proxies are used only when chosen. The About page's website and repository cards, the help links and the download links read `homepage` and `repository` and are hidden or report that the address is not set yet; the star reminder waits for a repository. The website links follow haskone's site layout (English at `/`, Chinese at `/zh/`). The release workflow titles releases "haskone" and its install check expects `haskone.exe`, the haskone uninstall entry and publisher.
   - Done: the icon set. `node scripts/icons.mjs [brand]` renders `brands/<brand>/icons/icon.ico` and `32x32.png` from the brand's logo and its optional pixel masters (haskone has one for each of 16, 20, 24, 30, 32, 36, 40, 42 and 48 px). `haskone-brand` exposes `ICON_ICO`, `ICON_PNG_32`, `LOGO_SVG` and `LOGO_MASTERS`; the program and service resources, the installer, the administrator copy's icon, the in-app logo and the website favicon and demo logos all take them from there. The build fails with a hint when a brand has no generated icons.
3. Replace user-visible "Argus" text in all 13 locale folders with the brand name placeholder that the localization system fills in.
   - Done: about 2,400 occurrences in the 14 `locales/` folders became `{product}`, which `argus_core::i18n` fills with the brand's `productName` when a catalog loads (`docs/development/i18n.md#product-name`). Keys such as `ArgusInstall` keep their names. The installer, the README demos and the website demo fill the same placeholder.
   - Kept: `Program Files\Argus Privileged\setup`, a real folder that changes with task 4.
   - Review: Korean and Turkish attach endings to the name (`{product}를`, `{product}'u`). They suit haskone's reading, but a brand with a different final sound needs those translations checked.
4. Derive executable, service, registry and folder names from the brand; check that haskone and Argus install side by side.
5. Make the community section of the About page list the brand's links, and hide it when there are none.
   - Done: each link shows its `title`, address, **Copy link** and **Open**. The glyph follows the id (`discord`, `forum` → discussion; `telegram`, `channel` → channel; `qq`, `group`, `chat`, `matrix` → chat; anything else → globe). **Open** sends `open_community_link` with the id, and `argus_app::commands::community_url` opens only addresses the brand lists. haskone lists none yet, so its About page has no community section.
   - Left over: the old QQ, Discord and Telegram texts in `locales/` (`settings.about.community.*`, `settings.about.channel.title`/`desc`/`join`, `settings.about.discord.*`) are unused and can be removed with the locale pass in task 3. Argus's `community` and `homepage` were removed from `resources/app.json`.
6. Theme loader: built-in plus user themes, live reload, validation with fallback. Can land after M0 if the brand work runs long.
   - Done: `argus_view_logic::themes` lists, reads (at most 256 KB) and validates themes in `<settings>\themes\`; `theme::set_design` swaps the theme in effect; the `themeFile` preference picks one (Settings → Language and appearance → Theme file, with **Open themes folder** and the reasons anything was skipped); the file in use is checked every 2 seconds and applied again when it changes. User guide: `docs/guide/settings/appearance.md#theme-file`.
   - Accepted keys: `light`/`dark` colours (not the motion timings or `heat-rgb`), `fonts`, `layout` (half to double the built-in value) and `lineHeight` (1.0–2.0). Not themeable: `fontSize` (the user's font size setting owns it) and `heat`.
   - Done (2026-12-24): a brand's default theme, `brands/<brand>/theme.json`, laid over the product theme (see [Colours](#colours)).
   - Contrast: `ink` on `window-bg`, `ink` on `layer`, and `on-accent` on `accent` must reach 4.5:1, or that mode keeps the built-in colours.
   - Not yet: bundled themes (high contrast), importing a theme by dropping a file, and Windows high-contrast mode overriding the theme.
