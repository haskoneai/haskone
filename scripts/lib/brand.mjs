// The names the program, its service and its installer use on a machine,
// derived from the brand (brands/<HASKONE_BRAND>/brand.json) exactly as the
// Rust side derives them (crates/haskone-brand, docs/project/
// branding-and-theming.md, "Derived runtime names"). Cargo's build output keeps
// its own name (target/<profile>/argus.exe); these are the installed names.
import { readFileSync } from "node:fs";
import { join, resolve } from "node:path";

export const DEFAULT_BRAND = "haskone";

/** `productName` reduced to ASCII letters and digits, as `haskone_brand::model::token`. */
export const token = (productName) => productName.replace(/[^A-Za-z0-9]/g, "");

/** Every derived name of a brand file's fields. */
export function brandNames({ productName, identifier, executable, publisher }) {
  for (const [key, value] of Object.entries({ productName, identifier, executable }))
    if (typeof value !== "string" || !value) throw Error(`brand.json: ${key} required`);
  const tok = token(productName);
  if (!tok) throw Error("brand.json: productName needs an ASCII letter or digit");
  const stem = executable;
  return Object.freeze({
    productName,
    publisher,
    identifier,
    token: tok,
    stem,
    exe: `${stem}.exe`,
    serviceName: `${tok}Privileged`,
    serviceNameDev: `${tok}PrivilegedDev`,
    serviceFolder: `${tok} Privileged`,
    serviceFolderDev: `${tok} Privileged Dev`,
    serviceExe: `${stem}-service.exe`,
    taskmgrLauncher: `${stem}-taskmgr-launcher.exe`,
    taskmgrRecover: `${stem}-taskmgr-recover.exe`,
    taskmgrUi: `${stem}-taskmgr-ui.exe`,
    // Under HKLM (the installer is per machine).
    uninstallKey: `Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\${productName}`,
    testPrefix: `${identifier}.test.`,
  });
}

/** A test identity of the brand: `<identifier>.test.<label>`. */
export const testIdentifier = (label, names = brand) => `${names.testPrefix}${label}`;

/** The brand folder's names; `name` defaults to HASKONE_BRAND, then "haskone". */
export function loadBrand(name = process.env.HASKONE_BRAND || DEFAULT_BRAND, root = resolve(import.meta.dirname, "../..")) {
  if (!/^[a-z0-9-]+$/.test(name)) throw Error(`HASKONE_BRAND ${JSON.stringify(name)}: use lowercase letters, digits and hyphens`);
  const folder = join(root, "brands", name);
  const file = JSON.parse(readFileSync(join(folder, "brand.json"), "utf8"));
  const trim = (url) => (url || "").replace(/\/+$/, "");
  // The repository and website are "" until the brand has them.
  return { ...brandNames(file), repository: trim(file.repository), homepage: trim(file.homepage), copyright: file.copyright, tagline: file.tagline, upstreamRepository: trim(file.upstream?.repository), logoColors: file.logoColors, folder, icon: join(folder, "icons", "icon.ico") };
}

/** The current brand's names. */
export const brand = loadBrand();
