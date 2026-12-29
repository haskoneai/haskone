// The active brand, written by scripts/content.mjs from brands/<name>/brand.json
// (docs/project/branding-and-theming.md). Pages take the product's name, logo, links
// and the upstream credit from here, never from literals.
import data from "../../content/brand.json";

export interface CommunityLink {
  id: string;
  title: string;
  url: string;
}

export interface Brand {
  productName: string;
  shortName: string;
  /** The name AI apps know the program by when they ask it about the computer. */
  aiName: string;
  /** The program's file name without `.exe`. */
  executable: string;
  /** The application identifier, which names its data folders. */
  identifier: string;
  publisher: string;
  copyright: string;
  tagline: string;
  description: string;
  /** "" until the site has a domain. */
  homepage: string;
  /** "" until the source is published. */
  repository: string;
  /** "" when there is no contact address. */
  contactEmail: string;
  upstream: { name: string; repository: string };
  community: CommunityLink[];
  /** The logo's colours; the site's palette is mixed from them (styles/tokens.css). */
  logoColors: {
    tile: string;
    tileTop: string;
    tileFoot: string;
    dotsTop: string;
    dotsFoot: string;
    /** The tile's gradient by time of day, for hask's face; left out, the day's. */
    dawnTop?: string;
    dawnFoot?: string;
    duskTop?: string;
    duskFoot?: string;
    nightTop?: string;
    nightFoot?: string;
  };
  /** The 10 × 10 mark of the About page's dots (brands/<brand>/dots.txt): `#` marked, `.` not. */
  dots: string[];
  /** Addresses derived from the brand by scripts/release.mjs. */
  links: { repo: string; origin: string; downloadOrigin: string };
}

export const brand = data as Brand;

/** The program's file, and where the installer puts it, as the demo shows them. */
export const appExe = `${brand.executable}.exe`;
export const appPath = `C:\\Program Files\\${brand.productName}\\${appExe}`;

/**
 * Text names the product as {product}, and what AI apps ask as {aiName}; the active brand fills it in
 * (docs/project/branding-and-theming.md). Translation runs first, so the
 * catalogs' keys and texts keep the placeholder and fit every brand.
 */
export const branded = (text: string) => text.replaceAll("{product}", brand.productName).replaceAll("{aiName}", brand.aiName);

/** The logo, copied to the site by scripts/content.mjs. */
export const brandLogo = "/assets/brand.svg";

/** Where visitors can reach the project, or null while there is nowhere yet. */
export const contactHref = brand.contactEmail
  ? `mailto:${brand.contactEmail}`
  : brand.repository
    ? `${brand.repository}/issues`
    : null;
