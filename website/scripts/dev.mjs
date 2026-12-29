// Prepares the website content for the development server, then keeps the
// development edition in step with the working tree. scripts/serve.mjs runs
// this as a child process and restarts it when a pipeline script changes.
import { watch } from "node:fs";
import { mkdir, mkdtemp, readFile, rename, rm, writeFile } from "node:fs/promises";
import { join, relative, resolve } from "node:path";
import { folders, prepareContent, prepareDevelopmentEdition, prepareEnglishDevelopmentEdition } from "./content.mjs";
import { contentDir, prune, putIfChanged, readSite, repoRoot, workDir } from "./paths.mjs";
import { buildRelease, unreleased, unreleasedRelease } from "./release.mjs";
import { languages } from "../src/lib/languages.ts";

const devDir = join(workDir, "dev");

async function releaseData() {
  // Nothing published yet: no cache to reuse, nothing to fetch.
  if (unreleased) return unreleasedRelease();
  for (const path of [join(workDir, "dist/release.json"), join(devDir, "release.json")]) {
    try {
      return JSON.parse(await readFile(path, "utf8"));
    } catch (error) {
      if (error.code !== "ENOENT") throw error;
    }
  }
  console.log("[website] Fetching and verifying release data for the first preview…");
  await mkdir(devDir, { recursive: true });
  const session = await mkdtemp(join(devDir, "release-"));
  try {
    const release = await buildRelease(
      repoRoot,
      join(workDir, "cache"),
      join(session, "downloads"),
      join(session, "feeds"),
    );
    await writeFile(join(session, "release.json"), JSON.stringify(release));
    await rename(join(session, "release.json"), join(devDir, "release.json"));
    return release;
  } finally {
    await rm(session, { recursive: true, force: true });
  }
}

const localPath = (path) => relative(repoRoot, resolve(path)).replaceAll("\\", "/");
// Inputs of site.json other than the documents themselves.
const siteSources = new Set([
  ...languages.map(language => language.readme),
  "PRIVACY.md",
  "resources/logo.svg",
  "brands/haskone/brand.json",
  "brands/haskone/logo.svg",
  "brands/haskone/icons/icon.ico",
  "brands/haskone/dots.txt",
  "website/public-settings.json",
  "docs/images/screenshot-dark.png",
  "docs/images/screenshot-en-dark.png",
]);
// English pages are in docs/, Chinese in docs-zh/.
const isDocument = (file) =>
  /^docs(-zh)?\//.test(file) && !file.startsWith("docs/project/") && file.endsWith(".md") && !file.endsWith("/AGENTS.md");

async function refreshDocuments() {
  const written = new Set();
  const writtenEn = new Set();
  const edition = await prepareDevelopmentEdition(written, true);
  const editionEn = await prepareEnglishDevelopmentEdition(writtenEn, true);
  await prune(join(contentDir, "docs", folders.dev), written);
  await prune(join(contentDir, "docs-en", folders.dev), writtenEn);
  const site = readSite();
  site.editions[1] = edition;
  if (site.editionsEn) site.editionsEn[1] = editionEn;
  await putIfChanged(contentDir, "site.json", JSON.stringify(site, null, 2));
}

const release = await releaseData();
console.log("[website] Preparing " + release.tag + " with the workspace documentation…");
await prepareContent(release, { worktree: true });
process.send?.("ready");

let queue = Promise.resolve(),
  timer,
  full = false;
function schedule(everything) {
  full ||= everything;
  clearTimeout(timer);
  timer = setTimeout(() => {
    const all = full;
    full = false;
    queue = queue
      .then(() => (all ? prepareContent(release, { worktree: true }) : refreshDocuments()))
      .catch((error) => console.error("[website]", error.message));
  }, 120);
}
const docDirs = ["docs", "docs-zh"];
for (const dir of [...docDirs, "website", "resources", "."]) {
  const root = join(repoRoot, dir);
  const docs = docDirs.includes(dir);
  watch(root, { recursive: docs, persistent: true }, (event, name) => {
    // Windows reports a renamed folder without its files; reread the whole edition.
    if (!name) return docs && schedule(false);
    const file = localPath(join(root, name));
    if (siteSources.has(file)) schedule(true);
    else if (isDocument(file) || file.startsWith("docs/images/") || (docs && !name.includes(".")))
      schedule(false);
  });
}
