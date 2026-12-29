# Website development

For pages, components, and publishing entry points, see the [README](README.md) and `docs/development/website.md`. This file lists only agent design constraints, pitfalls and verification requirements.

## Visual and layout constraints

- The visual direction follows the design the user approved and the app's own visual system (`resources/theme.json`). Do not bring in external design rule libraries. When a reference site is given, first implement it as the site actually does it, then add design. For colors and font sizes, first present options for the user to choose (the home page title uses no oversized font size and no neon colors).
- Keep the Argus logo flat and crisp: no glow, halo or ring, and do not use it as a light source. Each acknowledgement card shows only one supporter.
- The top bar keeps search, theme, language and download entries. GitHub (with its star count) is in the footer's Project column, and each product page links its own repository where it has one: the site serves several products, not all of them open source (user, 2026-12-26). When text grows longer in other languages, expand or wrap; do not hide existing information.
- Docs appearance and interaction follow the fumadocs.dev Spacious layout and components. `src/styles/docs.css` changes only the accent color, fonts and Chinese typography. Register sidebar icons in `pageIcons` in `scripts/content.mjs` and import them one by one in `src/lib/source.ts` (avoid importing all of lucide). Home page styles live in the `site` layer; class names must not match Tailwind utility classes (such as `grid`, `table`).

## Home page and localization

- Every language opens on `src/views/Landing.tsx` (words in `src/locales/landing/<language>.json`, styles in `src/styles/landing.css`). After changing `PRIVACY.md`, translate the changed blocks in `src/locales/*.json` and `src/locales/privacy/zh.json`, or the build stops. Site colours are mixed from the brand's `logoColors` in `src/styles/tokens.css`: do not write fixed brand colours elsewhere.

## Motion and performance

- Wrap moving content in scroll areas with `overflow: clip`. Page transitions use an outer React `<ViewTransition>`; paging inside the docs has no transition. Expandable `<details>` elements get `data-disclose` and are animated by `Disclosure.tsx`.
- Looping decorative animations change only `transform`/`opacity`. Give the section `data-motion` and register the pause in `[data-still]` in `global.css`. Do not put continuous animations inside a rounded `overflow: hidden` container. Write entrance animations only on the open-state selector (such as `.mast-menu[open] .mast-sheet`) so they do not run idle in the closed state or under `content-visibility: hidden`. Use only one looping animation per element, and merge translation and scaling into the same keyframes (to reduce per-frame main-thread cost).
- Sections below the first screen use `content-visibility: auto`. Dedicated styles are split into `landing.css` and `pages.css`. When a change may affect smoothness or loading, compare against the old build in a headless browser, alternating runs, on main-thread time per second, longest frame, and total blocking time under 4× CPU throttling.

## Preview and browser checks

- The user's `start-website.bat` is usually already running. For agent self-testing, prefer `start-website.bat build` + `preview --port <port>`. If a second dev server is really needed, set `ARGUS_NEXT_DIR=.next-<name>` and use another port as described in `docs/development/environment.md`; after testing, delete the directory and restore the `include` entry that Next.js writes into `tsconfig.json`.
- For local visual or interaction changes, preview only the affected pages and viewports. After changing shared layout, navigation, theme or responsive rules, build a preview and run `pnpm --dir website check:browser <preview URL>`, and check the screenshots in `target/official-web/review/` before reporting.

<!-- BEGIN:nextjs-agent-upgrade -->

## Next.js upgrade reminders

Upgrade reminders emitted by this project's installed Next.js CLI during `next dev` or `next build` are part of the `experimental.agentUpgrade` workflow. Follow these reminders' instructions while respecting user instructions declining upgrades.

<!-- END:nextjs-agent-upgrade -->
