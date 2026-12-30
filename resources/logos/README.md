# Logos

Single-colour logos of the servers, frameworks, languages and AI tools that the app names. They are drawn as tinted icons in each brand's colour (`src-gpui/src/frontend/logos.rs`).

- **Source:** [Simple Icons](https://simpleicons.org) 16.41.0, from the `simple-icons` npm package (`icons/<name>.svg`), unchanged. The brand colours in `logos.rs` come from the same package's data file.
- **Simple Icons' own license:** CC0-1.0 for the collection.
- **The logos remain their owners' trademarks.** Simple Icons notes that some of them carry their own terms. Each file's source and the terms it records:

| File | Brand | Terms recorded by Simple Icons | Brand guidelines |
| --- | --- | --- | --- |
| `php.svg` | PHP | CC-BY-SA-4.0 | <https://php.net/download-logos.php> |
| `apache.svg` | Apache | Apache-2.0 | <https://www.apache.org/foundation/press/kit> |
| `githubcopilot.svg` | GitHub Copilot | MIT | GitHub's brand guidelines |
| `nginx.svg` | NGINX | Trademark | <https://www.nginx.com/press/> |
| `mariadb.svg` | MariaDB | Trademark | <https://mariadb.com/about-us/logos/> |
| `mysql.svg` | MySQL | Trademark | <https://www.mysql.com/about/legal/logos.html> |
| `laravel.svg` | Laravel | Trademark | <https://github.com/laravel/art> |
| `wordpress.svg` | WordPress | Trademark | <https://wordpress.org/about/logos> |
| `symfony.svg` | Symfony | Trademark | <https://symfony.com/logo> |
| `drupal.svg` | Drupal | Trademark | <https://www.drupal.org/about/media-kit/logos> |
| `codeigniter.svg` | CodeIgniter | Trademark | <https://www.codeigniter.com/help/legal> |
| `nodedotjs.svg` | Node.js | Trademark | <https://nodejs.org/en/about/branding> |
| `html5.svg` | HTML5 | Trademark | <https://www.w3.org/html/logo/> |
| `python.svg` | Python | Trademark | <https://www.python.org/community/logos/> |
| `phpmyadmin.svg` | phpMyAdmin | Trademark | <https://www.phpmyadmin.net/> |
| `composer.svg` | Composer | Trademark | <https://getcomposer.org/> |
| `nextdotjs.svg` | Next.js | Trademark | <https://vercel.com/design/brands#next-js> |
| `nuxt.svg` | Nuxt | Trademark | <https://nuxt.com/design-kit> |
| `vite.svg` | Vite | Trademark | <https://vite.dev/> |
| `astro.svg` | Astro | Trademark | <https://astro.build/press/> |
| `ollama.svg`, `anthropic.svg`, `claude.svg`, `googlegemini.svg`, `mistralai.svg`, `openrouter.svg`, `huggingface.svg`, `deepseek.svg`, `perplexity.svg`, `cursor.svg`, `lmstudio.svg`, `meta.svg`, `qwen.svg`, `google.svg` | AI tools and providers | Trademark | Each company's brand page |

PHP logo: © The PHP Group, licensed under CC-BY-SA-4.0.

Code editors (the Localhost page's Open in… menu): `phpstorm.svg` (PhpStorm, JetBrains; trademark, <https://www.jetbrains.com/company/brand/>), `sublimetext.svg` (Sublime Text; trademark), `zedindustries.svg` (Zed; trademark), `windsurf.svg` (Windsurf; trademark, <https://windsurf.com/brand>), `vscodium.svg` (VSCodium; trademark), `notepadplusplus.svg` (Notepad++; trademark). `cursor.svg` above serves Cursor here too. VS Code has none: Simple Icons removed Microsoft's logos, so it shows the interface's code icon, and haskone Studio shows the app's own mark.

`antigravity.png` (Google Antigravity; trademark of Google LLC) is not from Simple Icons, which does not have it: it is the program's own icon, taken at 64 px from `Antigravity IDE.exe` with `PrivateExtractIcons`, and drawn in full colour as it is (`PICTURES` in `logos.rs`).

`openai.svg` (OpenAI; trademark, <https://openai.com/brand>) comes from Simple Icons 15.0.0: later releases no longer have it, because the company asked for its removal. A provider without a logo here shows the interface's own icon.

To add a logo: take the file from the same Simple Icons release, add it to the `logos!` table in `logos.rs` (AI models and services: `ai_logos.rs`) with its colour, and add a row here.

AI model families and providers, from [LobeHub's icons](https://github.com/lobehub/lobe-icons) (`@lobehub/icons-static-svg` 1.107.0, MIT for the collection; the marks remain their owners' trademarks), each file without its title and page styles: `agnes.svg`, `bytedance.svg`, `cerebras.svg`, `cloudflare.svg`, `cohere.svg`, `fireworks.svg`, `flux.svg`, `github.svg`, `groq.svg`, `ibm.svg`, `kilocode.svg`, `kimi.svg`, `ling.svg`, `liquid.svg`, `longcat.svg`, `microsoft.svg`, `minimax.svg`, `modelscope.svg`, `nebius.svg`, `nousresearch.svg`, `nvidia.svg`, `pollinations.svg`, `sambanova.svg`, `sensenova.svg`, `siliconcloud.svg`, `stepfun.svg`, `tencent.svg` (Hunyuan), `together.svg`, `xai.svg` (Grok), `xiaomi.svg` (MiMo), `zai.svg`. `ovh.svg` (OVH; trademark) is from Simple Icons 16.41.0. The table of all AI logos is `crates/haskone-core/src/ai_logos.rs`; the app and the web dashboard both use it.
