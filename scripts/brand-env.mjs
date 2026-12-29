// Prints the brand's names as KEY=value lines for $GITHUB_ENV, so the release
// workflow names its files after the brand (brands/<HASKONE_BRAND>/brand.json)
// instead of a fixed product. Usage: node scripts/brand-env.mjs >> "$GITHUB_ENV"
import { brand } from "./lib/brand.mjs";

const lines = {
  PRODUCT: brand.productName,
  STEM: brand.stem,
  PUBLISHER: brand.publisher,
};
for (const [key, value] of Object.entries(lines)) {
  if (/[\r\n]/.test(value)) throw Error(`brand.json: ${key} has a line break`);
  console.log(`${key}=${value}`);
}
