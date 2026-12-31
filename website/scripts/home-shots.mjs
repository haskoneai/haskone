// Turns the captures of the `website-home` steps into the home page's pictures
// (src/images/landing). The window's own title row is cut off: the page draws
// one with the active brand's name and logo (components/landing/HeroTabs.tsx).
//
// The Processes page is the guide's overview picture (scripts/guide-shots.mjs):
// its sample desktop has English names.
//
//   node scripts/ui-steps.mjs --language en-US website-home
//   node website/scripts/home-shots.mjs
import { createRequire } from "node:module";
import { mkdir } from "node:fs/promises";
import { join } from "node:path";
import { repoRoot, websiteRoot } from "./paths.mjs";

// Next.js brings sharp along.
const sharp = createRequire(createRequire(import.meta.url).resolve("next/package.json"))("sharp");
const from = join(repoRoot, "target/native-validation/steps-website-home");
const to = join(websiteRoot, "src/images/landing");
// The title row and the window's drawn edge, in the captures' pixels at 150 % scale.
const titleRow = 66,
  edge = 2;

await mkdir(to, { recursive: true });
for (const page of ["localhost", "projects", "intelligence", "models", "processes"])
  for (const theme of ["light", "dark"]) {
    const picture = sharp(
      page === "processes" ? join(repoRoot, `docs/images/screenshot-en-${theme}.png`) : join(from, `${page}-${theme}.png`),
    );
    const { width, height } = await picture.metadata();
    const { size } = await picture
      .extract({ left: edge, top: titleRow, width: width - 2 * edge, height: height - titleRow - edge })
      .webp({ quality: 88 })
      .toFile(join(to, `${page}-${theme}.webp`));
    console.log(`${page}-${theme}.webp ${Math.round(size / 1024)} KiB`);
  }
