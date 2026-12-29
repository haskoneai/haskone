# Hosting

Where haskone's public pieces should live, and why. Recommendation written 2026-12-24, prices checked 2026-12-25; nothing is deployed yet. The domain was added to Cloudflare's free plan on 2026-12-25 and waits for its name servers to change at the registrar.

## What needs hosting

| Piece | What it is | Size and traffic |
| --- | --- | --- |
| Website (`hask.one`, `www.hask.one`) | The Next.js static export in `target/official-web/dist/site`: home page, docs, changelog | Static files, no server code |
| Downloads (`dl.hask.one`) | Installer, portable ZIP, checksums | A few large files per release; every install and update fetches one |
| Update feed (`update.hask.one`) | The signed update manifests the app checks once a day | Tiny files, many requests |
| Source and releases | The repository, issues and release archives | GitHub, `github.com/haskoneai/haskoneai` |
| Stack downloads | Apache, PHP, MariaDB, Node and the other catalog entries | Fetched from each project's own site with a pinned SHA-256; haskone hosts none of them |

## Recommendation

**Cloudflare for the website, downloads and update feed; GitHub for source and release archives.**

- **Website:** Cloudflare Workers with static assets, as `website/scripts/workers.mjs` configures them. No server, free for a static site, a global CDN, and HTTPS on the custom domain without certificate work. The build already produces the folders the configurations point at.
- **Update feed:** the same, as its own Worker (`updates`). The manifests are signed (`updater.pubkey` and `pqPubkeys` in `resources/app.json`), so the host only has to serve them; it is not trusted.
- **Downloads:** Cloudflare R2 behind `dl.hask.one`, rather than static assets. Workers static assets refuse files over 25 MiB, which an installer or portable ZIP can reach. R2 charges nothing for downloads (egress), only for storage. GitHub Releases keep a copy of every file as the fallback and the archive.
- **DNS:** keep `hask.one` on Cloudflare so the three subdomains and their certificates are handled in one place.

Alternatives considered: GitHub Pages (free and simple, but no per-path headers or redirects the docs use, and the download files would need GitHub Releases alone, whose URLs change with every release); Netlify or Vercel (good for Next.js, but bandwidth on the free plans is capped and large downloads count against it). A server of our own (a VPS) is only needed once something dynamic is planned, such as the hosted admin in `branding-and-theming.md` or Fleet in phase 4.

## Limits and prices

- Requests for static files are free and unlimited on Cloudflare's free plan, with at most 20,000 files per version and 25 MiB per file. The site has about 2,550 files, none over 20 MB.
- R2 includes 10 GB of storage a month, then costs $0.015 per GB, with no charge for downloads. A price of $0.0185 per GB from January 2027 has been reported but not confirmed on Cloudflare's own pages.
- The only certain cost is the domain's yearly renewal.

Sources: Cloudflare's pages on [static asset billing](https://developers.cloudflare.com/workers/static-assets/billing-and-limitations), [Workers limits](https://developers.cloudflare.com/workers/platform/limits) and [R2 pricing](https://developers.cloudflare.com/r2/pricing).

## Before the first deployment

- Make `contact@hask.one` receive mail before the site names it. Cloudflare Email Routing (free) can forward it to an existing mailbox once the domain is active.
- Move `hask.one` to Cloudflare: add the site in the dashboard, then enter the two name servers Cloudflare gives at the domain's registrar. Until that is active, the site can only run on a `workers.dev` address.
- The website itself (`site` and `www`) can go first. `downloads` and `updates` have nothing to serve before the first release.
- Create the R2 bucket and the Cloudflare API token; the token lives in the CI secrets only (never in the repository).
- Fill `brand.json` `repository` with `https://github.com/haskoneai/haskoneai` at the first release; the site's "unreleased" mode switches off with it. The repository is public since 2026-12-29, but without a release the site's download and update links would lead nowhere.
- The update signing keys must exist first (`docs/development/release.md#update-signing-keys`); until then the update feed has nothing to serve.
