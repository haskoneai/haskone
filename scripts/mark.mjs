// Redraws haskone's mark into brands/haskone/: logo.svg, the masters
// icons/logo-<n>.svg and dots.txt (a 10 x 10 dot pattern of the h).
// Then run `node scripts/icons.mjs` to rebuild icon.ico and 32x32.png.
// Usage: node scripts/mark.mjs

import { writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { t } from "./lib/console-language.mjs";
import { DOTS, SIZES, master, vector } from "./lib/mark.mjs";

// Always haskone's folder: the swept tile with the h is its mark, whatever HASKONE_BRAND says.
const brand = join(dirname(fileURLToPath(import.meta.url)), "..", "brands", "haskone");

for (const size of SIZES) writeFileSync(join(brand, "icons", `logo-${size}.svg`), master(size));
writeFileSync(join(brand, "logo.svg"), vector());
writeFileSync(join(brand, "dots.txt"), DOTS.join("\n") + "\n");
console.log(t(
  "已写入 logo.svg、icons/logo-*.svg 和 dots.txt。接着运行 node scripts/icons.mjs。",
  "Wrote logo.svg, icons/logo-*.svg and dots.txt. Next run node scripts/icons.mjs.",
));
