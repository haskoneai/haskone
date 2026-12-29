# Website and Release Mirror

This page describes the architecture of `hask.one` and the release mirror, page content sources, build and deployment, search-engine and language-model outputs, email routing, and package manager manifests.

## Site Architecture

`hask.one` consists of four Workers Static Assets services running on the Free plan, serving only static files and redirect rules, plus one zone-level rule that rewrites paths based on `Accept` (see [Search Engines and Language Models](#search-engines-and-language-models)).

Service configurations live in [`website/`](../../website/) and build outputs go to `target/official-web/dist/`. Domains and their contents:

| Domain | Contents |
| --- | --- |
| `hask.one` | Eleven-language homepage, downloads, changelog, policies, Chinese and English stable and dev docs, doc search, `/llms.txt`, and `/.well-known/security.txt` |
| `www.hask.one` | Permanent redirect to the same path on the apex domain |
| `dl.hask.one` | Versioned installers, portable executables, `SHA256SUMS.txt`, and each language's release-notes file `release-notes.<locale>.json` |
| `update.hask.one` | `latest.json` and `beta.json`, plus `latest-v2.json` and `beta-v2.json` (Argus 0.9.0 added these two), with a 2-minute cache TTL |

The apex homepage includes the FAQ, and `/llms.txt` serves language models.

### Home Pages

Every language opens on [`views/Landing.tsx`](../../website/src/views/Landing.tsx): pictures of the app with a tab per page, the assistant's face, features, a list of what is inside, uses, platforms and FAQ. The [product definition](../project/product.md) says which words and claims to use. The pictures show the English app in every language.

The words are in `src/locales/landing/<language>.json`, with English as the source; names come from the active brand. A test compares every language with the English file. The styles are in `styles/landing.css`. The face (`components/landing/Avatar.tsx`) is the app's mark: with the `intro` prop it first plays the app's intro (bars rise, join into the h, and become the face). Its colours follow the visitor's time of day from the brand's optional `dawnTop` to `nightFoot` colours, falling back to the day colours. It moves only while it is on screen and stays still when the visitor asks for reduced motion.

The header holds the pages (Products, Docs, Download, FAQ), search, the download button, language and theme. The changelog is not in the header: it is the first link in the docs sidebar and in the footer. The GitHub link, with the star count, is in the footer.

The window under the headline shows pictures of the app by default. To show a working demo of the app with made-up readings instead, set `"hero": "live"` in `website/public-settings.json`; `"screenshots"` brings the pictures back. A running development server shows the change after a reload, the public site after the next build. The demo is in `src/components/landing/HeroLive.tsx` and its readings in `live-data.ts`; both show the English app, as the pictures do. When the app's pages change, update the demo with the pictures.

With the pictures, the first tab, **Live demo**, holds the whole app as a working replica: the window that Argus's site showed, restored from its history into `src/components/replica/` and renamed to haskone. `src/components/landing/LiveApp.tsx` draws it at desktop pixels and scales it to the tab; it loads only in the browser once the window nears the screen, and holds still while another tab shows (`replica/sight.ts`). Its source text is Chinese: Chinese pages show that, every other language the English app from `replica/i18n/en.ts`. Its Localhost and Intelligence pages are the simpler demo's (`LivePage` in `HeroLive.tsx`). Its Devices page (`Devices` in `replica/Pages.tsx`) lists a made-up network from `replica/devices.ts`; "Get device details" reveals the names, models, offers and pings the devices answer with. Until the replica's code arrives, the tab shows the Localhost picture with a loading note. Styles: `src/styles/replica-route.css` and `replica-live.css`; the loading note's are in `landing.css`, since the replica's own arrive with its code.

The home page before 2026-12-25, with the interactive demo (`views/Home.tsx`), was removed from the source.

To renew the pictures after the app's look changes:

```sh
node scripts/ui-steps.mjs --language en-US website-home
node website/scripts/home-shots.mjs
```

### Privacy Page

The page is built from `PRIVACY.md`. Its translations are kept block by block: Simplified Chinese in `src/locales/privacy/zh.json`, the others in `src/locales/<language>.json`. When a block of `PRIVACY.md` changes, the build and a test stop until every language has it. The translations of 2026-12-25 have not had a legal review.

### Policy Pages

Privacy, terms of use, legal, code signing and security share one layout (`src/views/Policy.tsx`): the title and a one-line summary, then the list of policies beside the one being read (a row of buttons on narrow screens). The terms of use come from `TERMS.md` and are English in every language, with a line saying so; the code signing page renders the README's "Code signing policy" section.

**Open before the first deployment:** the address in `contactEmail` in `brands/<name>/brand.json` must receive mail, because `security.txt` and the security page name it. While `repository` in the same file is empty, the website leaves out its links to issues, source files and releases.

### Products and Legal Pages

The site presents several products, not all of them open source. `website/src/lib/products.ts` lists them: for each, its name, words in English and Simplified Chinese, its license, where its code is (a repository, `"unpublished"` or `"closed"`), whether it can be had (`available`, `included` in another product, or `soon`) and what it is based on. From that list the site builds `/products/`, one page per product at `/products/<id>/`, the footer's Products column, the sitemap entries and the license table on `/legal/`. The legal page is one of the policies beside privacy, terms of use, code signing and security; its words are in `src/views/Legal.tsx`. A new product needs an entry in the list, its words in every `src/locales/<language>.json`, and a route file in each language's `products/[product]` folder only if a new language is added. Pages for a product that is not out yet say "Coming soon" and link no download.

Each product also has its own changelog: the app's is `/changelog/`, the others are at `/changelog/<id>/` (`changelogPath` in `products.ts`), with the products as tabs at the top of every one. Products that ship inside the app have no changelog files of their own: their page lists the app's entries whose bold label is exactly the product's name (for example `**hask**` or `**haskone Studio**`), under the app's versions. Product names are not translated, so the same label works in every language. hask's mark is the animated face (`components/landing/Avatar.tsx`); haskone Studio's is the same tile and time-of-day gradient with an animated `</>` (`components/landing/StudioMark.tsx`, its motion in `pages.css`).

### Colours and Type

Every colour of the site is mixed in `styles/tokens.css` from three of the brand's `logoColors` (`brands/<name>/brand.json`), which `lib/layout.tsx` writes on `<html>`. Changing the brand's logo colours recolours the site, docs included. `styles/look.css` holds the shell of the marketing pages: the flat header, round buttons and Bricolage Grotesque, which has no Cyrillic, Chinese, Japanese or Korean letters, so those languages use the system fonts.

The theme control in the header is one button (`ThemeButton` in `components/site/HeaderTools.tsx`): each press turns the page light or dark. The page follows the system until the first press, and again once it is turned back to the system's own look.

The website as it was before 2026-12-25 is in Git (commit `2f31eb08`), and a copy is kept outside Git in `archives.local/2026-12-25/website-before-new-home/`. Legacy `/questions/` URLs permanently redirect to the homepage FAQ.

## Page Content

Sources for each part of the site:

| Content | Source |
| --- | --- |
| `/docs/` (English), `/zh/docs/` (Chinese) | Stable release tag. English pages come from `docs/` and Chinese from `docs-zh/`; an upstream Argus tag keeps Chinese in `docs/` and English in `docs-en/`, which `website/scripts/content.mjs` (`sourceDir`) reads as well. A tag without English pages falls back to the development commit for `/docs/` |
| `/docs/dev/`, `/zh/docs/dev/`, download page system requirements, link preview images | The same `main` commit read at deploy time |
| Homepage data | See [sampling notes](../../website/src/data/README.md) |
| Release notes on homepage, download page, and changelog page | Per-language `changelog/<locale>.md` from the stable tag |
| Commit statistics | Development commit |
| GitHub stars, forks, and download counts | Fetched from the GitHub API at build time; star and fork counts are updated by the browser after the page loads |

The **What's new** link at the top of the homepage leads to the **Changelog** page in the current language, scrolled to the version shown on the homepage. The lower part of the homepage keeps summaries of recent versions.

When a stable tag predates the `changelog/` directory, release notes fall back to the root Chinese and English files. When a stable tag lacks a language, published-version entries for that language are taken from the `main` commit.

Local previews query the GitHub API at most once per hour and reuse the previous result on failure; if no result is available, the homepage omits stars, forks, and download counts.

After the page loads, the browser reads the current star and fork counts directly from the GitHub API (without cookies or the referring page address), updates the numbers in the footer and on the homepage, and stores them in local storage; pages within a minute of the last read do not read again. When GitHub is unreachable or the anonymous request limit is exceeded, the page keeps the newer of the build-time numbers and the last numbers read. The page's CSP therefore allows connections to `https://api.github.com`, as described in the [Privacy policy](../../PRIVACY.md).

### Documentation

Documentation uses Fumadocs and is published in both Chinese and English. Search indexes cover docs only and are downloaded and searched inside a Web Worker. Stable and dev versions in Chinese and English export separate compact indexes under `docs-search/`: `stable.json`, `dev.json`, `en-stable.json`, and `en-dev.json`.

After a doc page loads, the browser prefetches the index for the active language and version during idle time so the first search does not wait on download; other pages download the index when the search dialog opens. Index caching uses `stale-while-revalidate` and bypasses cache to redownload if the format does not match.

Search targets the selected version; clearing the version filter searches both versions with half the result slots each and the active version listed first. The top of the docs sidebar switches to the same page in the other version. The website and docs share the System, Light, and Dark theme preference.

Images referenced by docs are copied alongside pages at build time and bundled by Fumadocs with dimensions and content hashes. Theme-aware screenshots (`<picture>`) display the variant matching the active site theme; Markdown copies of pages keep only the light variant and link to the original file on GitHub.

### Multilingual Support

The website supports 11 languages, listed in the language menu in this order (`src/lib/languages.ts`): English, Simplified Chinese, Traditional Chinese, Spanish, German, Japanese, Korean, French, Russian, Turkish, and Ukrainian. Detailed documentation is provided in English (`/docs/`) and Simplified Chinese (`/zh/docs/`): documentation links on Simplified and Traditional Chinese pages point to the Chinese docs, while all other languages point to the English docs. Each language page takes its features and system requirements from the English README, or from the Chinese one for both Chinese languages.

Each language has its own URL prefix, with English unprefixed. The site does not auto-redirect by browser language: the root URL redirects only visitors who previously selected another language, and when a page's language differs from the visitor's preference, a banner below the header offers the matching version.

Changelog bodies use each language's own translation. When a translation is missing, Traditional Chinese falls back to Simplified Chinese and other languages fall back to English, with a notice before the body. Dates and UI controls follow the selected language.

## Build and Deployment

For local development, run `start-website.bat` in the repository root (default URL `http://localhost:4321`). The dev server maps workspace `docs/` and `docs-zh/` to `/docs/dev/` and `/zh/docs/dev/` respectively for live preview on save, while `/docs/` and `/zh/docs/` retain the stable docs.

Run `start-website.bat build` followed by `start-website.bat preview` to preview the full static site. For directory layout, local preview, and browser check commands, see [website/README.md](../../website/README.md).

### Building

In a checkout with complete release tags, run:

```powershell
pnpm install --frozen-lockfile
pnpm site:build
pnpm site:check
```

Next.js statically exports the download page and version metadata from verified release data, and the build script writes a Content Security Policy per page allowing only that page's inline script hashes.

### Release Mirror

The build verifies both executables against the published SHA-256 checksums and validates the installer and signed release notes with the client's public key; if the manifest includes [ML-DSA signatures](release.md#post-quantum-signatures), those are verified as well. Files for current channels are served preferentially from the mirror; individual files over 25 MiB and historical versions redirect to the matching GitHub Release assets. Whenever Free-plan quotas change, check [Cloudflare Limits](https://developers.cloudflare.com/workers/platform/limits/).

The build output `release.json` retains download metadata for both the stable and beta channels. Both local static validation and post-deploy `downloads` public verification check the installers and portable binaries referenced by both channels—size, SHA-256, and upstream redirects for oversized files—checking once when both channels point to the same version.

A missing or corrupted beta file fails the download mirror stage and halts subsequent update-manifest and website deployments.

### Deploying

`website/scripts/workers.mjs` writes the config of each service from the active brand (its name and `homepage` in `brands/<brand>/brand.json`) to `target/official-web/cloudflare/<service>.json`; `deploy.mjs` does this by itself. Deploy `downloads`, `updates`, `site`, and `www` in order, running `node website/scripts/verify.mjs <service>` against the public endpoint after each step before continuing; website pages must match the current build byte for byte.

Run a dry run before deploying:

```powershell
node website/scripts/workers.mjs
pnpm dlx wrangler@4.156.2 deploy --dry-run --config target/official-web/cloudflare/site.json
```

For production deployment, run the same command without `--dry-run`.

After rolling back a release, rebuild and redeploy from the latest official release, and purge cached files on Cloudflare for the withdrawn release if needed.

### Deployment Workflow

The workflow invokes a pinned version of Wrangler through `website/scripts/deploy.mjs`. For 429 responses, select 5xx gateway errors, and explicit connection timeouts, it retries up to three times with 5-second and 15-second delays. Authentication, permission, and configuration errors fail immediately; after deployment succeeds, public verification still runs stage by stage.

GitHub Actions uses the Secret `CLOUDFLARE_API_TOKEN` and variable `CLOUDFLARE_ACCOUNT_ID`. The deploy token grants `Individual Workers Editor` on the four `haskone-*` Workers and `Workers Routes Write` on `hask.one`.

When `ARGUS_WEBSITE_DEPLOY=true`, completing a GitHub Release invokes [`website.yml`](../../.github/workflows/website.yml); it can also be triggered manually from Actions on `main`. The workflow deploys only from `main` or version tags and aborts before building if the ref does not match or the token or account ID is missing.

## Search Engines and Language Models

Page titles, descriptions, canonical URLs, language alternates, and structured data are generated at build time. Structured data is declared per page:

- Homepage: WebSite, Organization (name and logo), SoftwareApplication, and FAQPage
- Download page: SoftwareApplication
- Documentation pages: Article and BreadcrumbList

Pages present in both dev and stable use the stable URL as canonical; dev-only pages use their own URL as canonical. The sitemap lists canonical URLs only, with last-modified dates taken from the release date or the doc's last commit date.

The picture that chats and social networks show for a link is `website/src/images/social/social-<language>.jpg` (1200 × 630). After changing the brand, the headline or the home page's pictures, draw them again with `node website/scripts/social.mjs`.

Documentation descriptions take the first paragraph of body text up to the last complete sentence within 150 characters.

### Machine-Readable Files

`/llms.txt` follows the [llms.txt](https://llmstxt.org/) format, summarizing the homepage overview, differences from Task Manager, FAQ, and Markdown URLs for English stable documentation, with an entry point to Chinese documentation listed at the end. Its content is drawn from homepage and doc data and updates on every build. `/llms-full.txt` contains the full text of English stable documentation.

Markdown copies of Chinese and English documentation pages (`/llms.mdx/zh/docs/.../content.md` and `/llms.mdx/docs/.../content.md`) are provided for tools, with the response header `X-Robots-Tag: noindex` so they do not appear in search results.

`robots.txt` allows crawling all pages, excluding only Next.js navigation data files and `index.md` below. It declares `ai-train=yes, search=yes, ai-input=yes` per [Content Signals](https://contentsignals.org/), matching the intent of serving `/llms.txt`.

### Markdown Negotiation

When a request's `Accept` header includes `text/markdown`, a page URL returns that page's Markdown.

Cloudflare's Markdown for Agents requires a Pro plan or higher, and `run_worker_first` on Workers returns 429 once the Free quota is exhausted, taking down the entire site. Instead, `website/scripts/markdown.mjs` writes an `index.md` next to every page at build time:

- Documentation reuses the copies under `/llms.mdx/`.
- Other pages convert `<main>`, skipping controls, hidden elements, and interactive demos marked `data-markdown="skip"`.
- Frontmatter YAML records the title, description, and URL.

`_headers` adds `Vary: Accept` to both pages and Markdown copies. Requests are routed to `index.md` by a zone-level URL Rewrite Rule; see [Creating the URL Rewrite Rule](#creating-the-url-rewrite-rule).

URLs without a trailing slash are redirected by static assets to the trailing-slash URL first, then rewritten by the rule. Post-deploy `site` verification tests negotiation against `/en/download/`; a missing rule emits a warning rather than aborting deployment.

New pages automatically get Markdown copies; mark interactive demo sections with `data-markdown="skip"`.

### Creating the URL Rewrite Rule

> [!IMPORTANT]
> This rule is not managed by deployment and must be created once after the site deploys `index.md`. Creating it before deployment causes Markdown requests to return 404.

In the Cloudflare dashboard under the `hask.one` zone, create a URL Rewrite Rule:

1. Select **Rules → Overview**, then **Create rule → URL Rewrite Rule**.
2. Choose **Custom filter expression** and enter the following under **Edit expression**. Restricting to the apex host avoids rewriting `dl`, `update`, and `www` requests in the same zone.

   ```text
   http.host eq "hask.one" and any(http.request.headers["accept"][*] contains "text/markdown") and ends_with(http.request.uri.path, "/")
   ```

3. Under **Path**, select **Rewrite to → Dynamic** and enter the following expression; leave **Query** unchanged.

   ```text
   concat(http.request.uri.path, "index.md")
   ```

## Email and Package Manifests

`contact@hask.one` receives general inquiries and `security@hask.one` receives private vulnerability reports. Both forward to verified inboxes via Cloudflare Email Routing, with destination addresses managed in Cloudflare.

`emailRoutingVerified` in `website/public-settings.json` controls whether email links appear in the multilingual footer, security reporting page, and `security.txt`. The `security.txt` expiration date is refreshed on each build.

The build also reuses `scripts/lib/packages.mjs` to generate draft WinGet (1.28.0, default `en-US` plus `zh-CN`) and Scoop manifests in `target/official-web/dist/packages/`, using versioned upstream URLs and matching SHA-256 hashes. Validate WinGet manifests with `node scripts/packages.mjs validate <manifest-dir>`; for automated submission setup, see [Publishing to WinGet](release.md#publishing-to-winget). Publish the corresponding install commands only after the package repository merges the PR and installation is verified.
