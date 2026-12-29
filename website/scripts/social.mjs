// Draws the picture that links to the site show in chats and social networks:
// the brand's logo and name, the home page's headline and lead, and the
// Localhost page, 1200 x 630, one per language (src/images/social). Run it
// after changing the brand, the headline or the pictures of the home page.
//
//   node website/scripts/social.mjs
import { mkdir, readFile, rm, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { pathToFileURL } from "node:url";
import { Browser } from "./browser.mjs";
import { repoRoot, websiteRoot, workDir } from "./paths.mjs";
import { brand, brandName } from "./release.mjs";
import { languages } from "../src/lib/languages.ts";

const to = join(websiteRoot, "src/images/social");
const url = (...parts) => pathToFileURL(join(...parts)).href;
const escape = (text) => text.replace(/[&<>"]/g, (c) => `&#${c.charCodeAt(0)};`);
const { tile, dotsTop, dotsFoot } = brand.logoColors;

const html = (tag, words) => `<!doctype html><html lang="${tag}"><meta charset="utf-8"><style>
@font-face { font-family: Brand; font-weight: 200 800; src: url("${url(websiteRoot, "src/fonts/bricolage/latin.woff2")}"); }
* { box-sizing: border-box; margin: 0 }
body { width: 1200px; height: 630px; overflow: hidden; position: relative; padding: 56px 60px; color: #fff;
  font-family: "Segoe UI Variable Text", "Segoe UI", "Microsoft YaHei UI", "Yu Gothic UI", "Malgun Gothic", system-ui, sans-serif;
  background: radial-gradient(900px 560px at 100% 100%, color-mix(in srgb, ${dotsFoot} 26%, transparent), transparent),
    linear-gradient(135deg, color-mix(in srgb, ${tile} 70%, #000), ${tile}) }
header { display: flex; align-items: center; gap: 18px; font: 700 40px Brand, sans-serif }
header img { width: 60px; height: 60px }
h1 { margin-top: 44px; width: 520px; font-size: 58px; line-height: 1.12; font-weight: 700; letter-spacing: -0.02em; text-wrap: balance; overflow-wrap: break-word }
h1 b { color: color-mix(in srgb, ${dotsTop} 65%, #fff) }
p { margin-top: 24px; width: 470px; font-size: 23px; line-height: 1.45; color: #ffffffc8; display: -webkit-box; -webkit-box-orient: vertical; -webkit-line-clamp: 6; overflow: hidden }
.app { position: absolute; left: 610px; top: 118px; width: 960px; border-radius: 14px; box-shadow: 0 0 0 1px #ffffff2e, 0 30px 70px #0009 }
</style><header><img src="${url(repoRoot, "brands", brandName, brand.logo)}">${escape(brand.productName)}</header>
<h1>${escape(words.headline[0])}${/[a-zа-яіїєґ]$/i.test(words.headline[0]) ? " " : "<br>"}<b>${escape(words.headline[1])}</b></h1>
<p>${escape(words.lead.replaceAll("{product}", brand.productName))}</p>
<img class="app" src="${url(websiteRoot, "src/images/landing/localhost-dark.webp")}">`;

await mkdir(to, { recursive: true });
const browser = await Browser.launch();
try {
  const page = await browser.newPage({ width: 1200, height: 630 });
  for (const { id, tag } of languages) {
    const words = JSON.parse(await readFile(join(websiteRoot, "src/locales/landing", id + ".json"), "utf8"));
    const file = join(workDir, "social.html");
    await writeFile(file, html(tag, words));
    await page.goto(pathToFileURL(file).href, 100);
    await page.eval(async () => {
      await document.fonts.ready;
      await Promise.all([...document.images].map((image) => image.decode()));
    });
    await page.screenshot(join(to, `social-${id}.jpg`));
    await rm(file);
    console.log(`social-${id}.jpg`);
  }
} finally {
  await browser.close();
}
