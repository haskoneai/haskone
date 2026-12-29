// Prepares the generated inputs of the website: the documentation of both
// editions as Fumadocs content, the release snapshot in site.json, and the
// images the pages link to. Files are written only when they change, so a
// running development server reloads just what moved.
import { execFileSync } from "node:child_process";
import { existsSync } from "node:fs";
import { createRequire } from "node:module";
import { readFile, readdir, glob } from "node:fs/promises";
import { join, posix } from "node:path";
import MarkdownIt from "markdown-it";
import GithubSlugger from "github-slugger";
import {
  assetsDir,
  contentDir,
  prune,
  putIfChanged,
  repoRoot as root,
  siteFormat,
  websiteRoot,
  workDir,
} from "./paths.mjs";
import { brand, brandName, downloadOrigin, origin, repo, repositoryStats } from "./release.mjs";
import { languages } from "../src/lib/languages.ts";
import { labelTables, translateHtml } from "./translate-html.mjs";

// Next.js brings sharp along.
const sharp = createRequire(createRequire(import.meta.url).resolve("next/package.json"))("sharp");

const git = (args) =>
  execFileSync("git", args, { cwd: root, maxBuffer: 32 * 1024 * 1024 });
const fileAt = (ref, file) => git(["show", ref + ":" + file]);
const markdown = new MarkdownIt({ html: false });
// English documentation is at the root (/docs/); Chinese under /zh/docs/.
export const bases = { stable: "/zh/docs/", dev: "/zh/docs/dev/" };
export const basesEn = { stable: "/docs/", dev: "/docs/dev/" };
// Folders in parentheses add nothing to the URL: the stable edition lives at /docs/ (or /zh/docs/).
export const folders = { stable: "(stable)", dev: "dev" };
const notes = {
  zh: { stable: "随正式版发布", dev: "main 分支 · 含未发布改动" },
  en: { stable: "Published with the release", dev: "main branch · unreleased changes" },
};
const icons = { stable: "BookMarked", dev: "GitBranch" };

// Read a repository file from the working tree (development) or from the documented commit.
const source = (docs, file) =>
  docs.worktree ? readFile(join(root, file)) : fileAt(docs.ref, file);

export function routeFor(file, base, docsDir = "docs") {
  return (
    base +
    file
      .slice((docsDir + "/").length)
      .replace(/(^|\/)README\.md$/, "$1")
      .replace(/\.md$/, "/")
  );
}
// docs/guide/README.md is the folder's index page; other names keep their stem.
const pageName = (file, docsDir = "docs") =>
  file.slice((docsDir + "/").length).replace(/(^|\/)README\.md$/, "$1index.md").replace(/\.md$/, "");
// A page that opens a folder of its pages (folderPages) is that folder's index:
// its address does not change.
export const contentFile = (file, id, opensFolder = false, docsDir = "docs") =>
  docsDir + "/" + folders[id] + "/" + pageName(file, docsDir) + (opensFolder ? "/index" : "") + ".md";

// Sidebar icons (lucide names, resolved in src/lib/source.ts); a new document simply has none.
const pageIcons = {
  "docs/README.md": "BookOpen",
  "docs/start/README.md": "CircleHelp",
  "docs/start/quick-start.md": "Rocket",
  "docs/start/install.md": "Download",
  "docs/start/comparison.md": "Scale",
  "docs/guide/README.md": "MousePointerClick",
  "docs/guide/processes.md": "ListTree",
  "docs/guide/performance.md": "ChartLine",
  "docs/guide/services.md": "ServerCog",
  "docs/guide/connections.md": "Network",
  "docs/guide/history.md": "History",
  "docs/guide/resident-mode.md": "Keyboard",
  "docs/guide/settings.md": "Settings",
  "docs/guide/metrics.md": "Calculator",
  "docs/guide/hardware-data.md": "Cpu",
  "docs/guide/troubleshooting.md": "Wrench",
  "docs/guide/devices.md": "MonitorSmartphone",
  "docs/guide/ai.md": "Brain",
  "docs/guide/dev-stack.md": "Server",
  "docs/hask/README.md": "Sparkles",
  "docs/studio/README.md": "SquarePen",
  "docs/development/README.md": "Terminal",
  "docs/development/build.md": "Hammer",
  "docs/development/performance.md": "Gauge",
  "docs/development/gpui.md": "AppWindow",
  "docs/development/environment.md": "Variable",
  "docs/development/release.md": "Tag",
  "docs/development/website.md": "Globe",
  "docs/development/signing.md": "BadgeCheck",
  "docs/development/i18n.md": "Languages",
  "docs/development/security.md": "ShieldCheck",
  "docs/development/docs-style.md": "PenLine",
  "docs/architecture/README.md": "LayoutDashboard",
  "docs/architecture/tech-stack.md": "Layers",
  "docs/architecture/core.md": "Activity",
  "docs/architecture/host.md": "Monitor",
  "docs/architecture/privileged-service.md": "Shield",
  "docs/architecture/administrator-startup.md": "KeyRound",
  "docs/architecture/task-manager.md": "ArrowLeftRight",
  "docs/architecture/frontend.md": "PanelsTopLeft",
  "docs/design/README.md": "Palette",
  "docs/design/charts.md": "ChartSpline",
  "docs/design/window.md": "PanelTop",
  "docs/design/hotkey.md": "Command",
  "docs/roadmap.md": "Map",
  "docs/known-issues.md": "TriangleAlert",
};

// A page's description: its opening paragraph up to the last whole sentence
// that fits the length search results show, cut with an ellipsis only when the
// first sentence alone is too long.
export function excerpt(text, limit = 150) {
  if (text.length <= limit) return text;
  const cut = text.slice(0, limit);
  const end = Math.max(...["。", "！", "？", ". "].map((mark) => cut.lastIndexOf(mark)));
  return end >= 40 ? cut.slice(0, end + 1).trimEnd() : cut.slice(0, limit - 1) + "…";
}

export function documentPage(file, text, id, { updated = "", label = "", opensFolder = false, docsDir = "docs", base = bases[id], repositoryFile = file } = {}) {
  const body = text.replace(/\r\n/g, "\n");
  const heading = /^# (.+)$/m.exec(body);
  if (!heading) throw Error("Missing document title in " + file);
  const title = heading[1].trim();
  let content = body
    .slice(heading.index + heading[0].length)
    .trimStart()
    // Older indexes open with an ASCII folder tree; the sidebar shows the same structure.
    .replace(/^`{3}[^\n]*\ndocs\/\n[\s\S]*?\n`{3}\s*/, "");
  // The documentation index becomes cards for each chapter group; keep its introduction.
  if (file === docsDir + "/README.md") content = content.split(/^## /m)[0].trim() + "\n";
  const lead = markdown
    .parse(content, {})
    .find((t) => t.type === "inline" && t.content.length > 25);
  const summary = excerpt(
    lead?.children
      ?.map((t) => t.content)
      .join("")
      .replace(/\s+/g, " ") ?? "",
  );
  const iconKey = "docs/" + file.slice((docsDir + "/").length);
  const front = {
    // The sidebar and search use the chapter name from the index; the page shows its own title.
    title: label || title,
    heading: title,
    description: summary || title,
    source: file,
    // Where the page is in the repository at the edition's commit (sourceDir).
    file: repositoryFile,
    updated,
    // Earlier links to the page used GitHub's fragment for the title.
    anchor: new GithubSlugger().slug(title),
    ...(pageIcons[iconKey] && { icon: pageIcons[iconKey] }),
    ...(content.includes("<details>") && { disclosures: true }),
  };
  return {
    path: routeFor(file, base, docsDir),
    file: contentFile(file, id, opensFolder, docsDir),
    markdown:
      "---\n" +
      Object.entries(front)
        .map(([key, value]) => key + ": " + JSON.stringify(value))
        .join("\n") +
      "\n---\n\n" +
      content,
  };
}

// The images a document shows, as written: Markdown images and the sources of
// <picture> (an image for each theme), outside fenced code.
export function imagesOf(text) {
  const images = new Set();
  let fence = "";
  for (const line of text.split("\n")) {
    const [, marker, rest] = /^ {0,3}(`{3,}|~{3,})(.*)$/.exec(line) ?? [];
    if (fence) {
      if (marker?.[0] === fence[0] && marker.length >= fence.length && !rest.trim()) fence = "";
      continue;
    }
    if (marker) {
      fence = marker;
      continue;
    }
    for (const [, href] of line.matchAll(/(?:!\[[^\]]*\]\(<?|\b(?:src|srcset)=")([^)>"\s]+)/g))
      if (!/^(?:[a-z][\w+.-]*:|\/|#)/i.test(href)) images.add(decodeURIComponent(href));
  }
  return [...images];
}

// docs/project/ holds the project's own plans and legal notes, not user
// documentation: never published on the site.
const isProjectDocument = (file) => file.startsWith("docs/project/");

// The guide is written about Argus, the upstream project; the site shows it
// with the brand's names. Names that stay Argus in the program (argus.log,
// .argus-history, --argus-… switches, the argustask.com addresses) are left.
export function brandDocument(text, names = brand) {
  const token = names.productName.replace(/[^A-Za-z0-9]/g, "");
  const stem = names.executable;
  // Addresses keep their path: only the text between them is renamed.
  return text.split(/(https?:\/\/[^\s)>\]"'`]+)/).map((part, i) => (i % 2 ? part : renamed(part))).join("");
  function renamed(text) {
    return text
      .replace(/\bArgusPrivileged\b/g, `${token}Privileged`)
      .replace(/dev\.argus\.taskmanager/g, names.identifier)
      .replace(/\bargus-(service|taskmgr-[a-z]+|admin|helper|launcher)\.exe\b/g, `${stem}-$1.exe`)
      .replace(/(?<![-.\w])argus\.exe\b/g, `${stem}.exe`)
      .replace(/(?<![-.\w])argus(?![-.\w])/g, stem)
      .replace(/\bArgus\b/g, names.productName);
  }
}

export async function workspaceDocuments(docsDir = "docs") {
  return (await Array.fromAsync(glob(docsDir + "/**/*.md", { cwd: root })))
    .map((name) => name.replaceAll("\\", "/"))
    .filter((name) => !name.endsWith("/AGENTS.md") && !isProjectDocument(name))
    .sort();
}

// The documentation index lists every chapter in reading order; the sidebar
// follows it. An item indented under another is one of its pages: x/y.md's
// pages live in x/y/, and x/y.md opens the folder they make in the sidebar.
export function navigation(index, routes, docsDir = "docs", otherLabel = "其他页面") {
  const groups = [];
  let group;
  const seen = new Set();
  for (const line of index.replace(/\r\n/g, "\n").split("\n")) {
    const heading = /^## (.+)$/.exec(line);
    if (heading) {
      group = { label: heading[1].trim(), items: [] };
      groups.push(group);
      continue;
    }
    const item = /^( *)[-*] \[([^\]]+)\]\(([^)#]+)\)(?:\s*[：:]\s*(.+))?/.exec(line);
    if (!item || !group) continue;
    const file = posix.normalize(posix.join(docsDir, item[3]));
    if (!routes[file] || seen.has(file)) continue;
    const entry = { label: item[2], file, path: routes[file], note: item[4]?.replaceAll("`", "").trim() ?? "" };
    const parent = group.items.at(-1);
    if (item[1] && parent && file.startsWith(parent.file.slice(0, -3) + "/")) (parent.children ??= []).push(entry);
    else group.items.push(entry);
    seen.add(file);
  }
  const listed = new Set(groups.flatMap((g) => g.items.flatMap((i) => [i.file, ...(i.children ?? []).map((c) => c.file)])));
  const rest = Object.keys(routes).filter(
    (file) => file !== docsDir + "/README.md" && !listed.has(file),
  );
  if (rest.length)
    groups.push({
      label: otherLabel,
      items: rest.map((file) => ({
        label: file.slice(docsDir.length + 1, -3),
        file,
        path: routes[file],
        note: "",
      })),
    });
  return groups.filter((g) => g.items.length);
}

// The pages that open a folder of their own pages (x/y.md with pages in x/y/).
export const folderPages = (nav) =>
  new Set(nav.flatMap((group) => group.items.filter((item) => item.children?.length).map((item) => item.file)));

// The edition's meta.json files by path. The edition folder is a root folder,
// so the selector at the top of the sidebar lists both editions and moves to
// the same page in the other one. As on fumadocs.dev, each chapter of the
// index is a section under a separator; a page with pages of its own is a
// folder that its page opens, with those pages in the index's order.
export function editionMetas(edition, docsDir = "docs") {
  const metas = {};
  const rootPages = ["index"];
  const folders = folderPages(edition.nav);
  for (const group of edition.nav) {
    rootPages.push("---" + group.label + "---");
    for (const item of group.items) {
      if (!folders.has(item.file)) {
        rootPages.push(pageName(item.file, docsDir));
        continue;
      }
      const folder = pageName(item.file, docsDir);
      rootPages.push(folder);
      metas[folder + "/meta.json"] = JSON.stringify(
        { title: item.label, pages: item.children.map((child) => pageName(child.file, docsDir).slice(folder.length + 1)) },
        null,
        2,
      );
    }
  }
  metas["meta.json"] = JSON.stringify(
    { title: edition.label, description: edition.note, icon: icons[edition.id], root: true, pages: rootPages },
    null,
    2,
  );
  return metas;
}

// Where a language's documents are at a commit. haskone keeps English in
// docs/ and Chinese in docs-zh/; upstream Argus releases kept Chinese in docs/
// and English in docs-en/. Pages keep the upstream names as their keys
// (docs/… Chinese, docs-en/… English: `docsDir`), which routes, icons and the
// site's language checks use; `dir` is where they are read from.
export function sourceDir(docs, docsLang) {
  const split = docs.worktree
    ? existsSync(join(root, "docs-zh", "README.md"))
    : git(["ls-tree", "--name-only", docs.ref, "--", "docs-zh/README.md"]).toString().trim() !== "";
  if (docsLang === "en") return split ? "docs" : "docs-en";
  return split ? "docs-zh" : "docs";
}

async function prepareEdition({ id, label, requested, worktree, docsDir = "docs", docsLang = "zh" }, written) {
  const base = docsLang === "en" ? basesEn[id] : bases[id];
  const ref = git(["rev-parse", "--verify", requested + "^{commit}"])
    .toString()
    .trim();
  const docs = { ref, worktree };
  const dir = sourceDir(docs, docsLang);
  // The repository path of a page by its key, and the key of a repository path.
  const keyOf = (file) => docsDir + file.slice(dir.length);
  const fileOf = (key) => dir + key.slice(docsDir.length);
  const names = (
    worktree
      ? await workspaceDocuments(dir)
      : git(["ls-tree", "-r", "-z", "--name-only", ref, "--", dir])
          .toString()
          .split("\0")
  )
    .filter((f) => f.startsWith(dir + "/") && f.endsWith(".md") && !f.endsWith("/AGENTS.md") && !isProjectDocument(f) && !f.startsWith(dir + "/images/"))
    .map(keyOf);
  const routes = Object.fromEntries(names.map((file) => [file, routeFor(file, base, docsDir)]));
  const indexFile = docsDir + "/README.md";
  if (!routes[indexFile]) throw Error("Missing " + label + " documentation index");
  const nav = navigation(
    brandDocument((await source(docs, fileOf(indexFile))).toString()),
    routes,
    docsDir,
    docsLang === "en" ? "Other pages" : "其他页面",
  );
  const labels = new Map(
    nav.flatMap((group) => group.items.flatMap((i) => [i, ...(i.children ?? [])])).map((i) => [i.file, i.label]),
  );
  const opensFolder = folderPages(nav);
  // One git call gives the date of the last commit that touched each document in this edition.
  const updated = {};
  let date = "";
  for (const line of git(["log", "--format=%x00%cs", "--name-only", ref, "--", dir])
    .toString()
    .split("\n")) {
    if (line.startsWith("\0")) date = line.slice(1);
    else if (line.startsWith(dir + "/") && !updated[keyOf(line)]) updated[keyOf(line)] = date;
  }
  for (const file of names) {
    const page = documentPage(file, brandDocument((await source(docs, fileOf(file))).toString()), id, {
      repositoryFile: fileOf(file),
      updated: updated[file] ?? "",
      label: file === indexFile ? (docsLang === "en" ? "Documentation" : "文档首页") : labels.get(file),
      opensFolder: opensFolder.has(file),
      docsDir,
      base,
    });
    await putIfChanged(contentDir, page.file, page.markdown);
    written.add(join(contentDir, page.file));
    // Each image sits where its path leads from the page's new place (a page
    // that opens a folder lives a level down), and Fumadocs imports it there.
    for (const href of imagesOf(page.markdown)) {
      const image = posix.join(posix.dirname(fileOf(file)), href);
      if (!image.startsWith("docs/images/")) throw Error(file + " shows " + href + ": images belong in docs/images/");
      const copy = posix.join(posix.dirname(page.file), href);
      await putIfChanged(contentDir, copy, await source(docs, image));
      written.add(join(contentDir, copy));
    }
  }
  const edition = { id, label, note: notes[docsLang][id], ref, base, folder: folders[id], dir, keyDir: docsDir, routes, nav };
  for (const [path, json] of Object.entries(editionMetas(edition, docsDir))) {
    const meta = docsDir + "/" + folders[id] + "/" + path;
    await putIfChanged(contentDir, meta, json);
    written.add(join(contentDir, meta));
  }
  return edition;
}

// The development edition follows the working tree locally and the deployed main commit in CI.
export function prepareDevelopmentEdition(written, worktree = !process.env.ARGUS_DOCS_DEV_REF) {
  return prepareEdition(
    {
      id: "dev",
      label: "开发版",
      requested: worktree ? "HEAD" : process.env.ARGUS_DOCS_DEV_REF,
      worktree,
    },
    written,
  );
}
export function prepareStableEdition(written, release) {
  return prepareEdition(
    { id: "stable", label: "稳定版" + (release.unreleased ? "" : " " + release.tag), requested: release.tag, worktree: false },
    written,
  );
}
export function prepareEnglishDevelopmentEdition(written, worktree = !process.env.ARGUS_DOCS_DEV_REF) {
  return prepareEdition(
    {
      id: "dev",
      label: "Development",
      requested: worktree ? "HEAD" : process.env.ARGUS_DOCS_DEV_REF,
      worktree,
      docsDir: "docs-en",
      docsLang: "en",
    },
    written,
  );
}
export function prepareEnglishStableEdition(written, release, worktree = !process.env.ARGUS_DOCS_DEV_REF) {
  // An upstream release has English in docs-en/; a haskone release in docs/ beside docs-zh/.
  const hasStableEn = git(["ls-tree", "-z", "--name-only", release.tag, "--", "docs-en/README.md", "docs-zh/README.md"])
    .toString()
    .includes("README.md");
  return prepareEdition(
    {
      id: "stable",
      label: "Stable" + (release.unreleased ? "" : " " + release.tag),
      requested: hasStableEn ? release.tag : worktree ? "HEAD" : process.env.ARGUS_DOCS_DEV_REF,
      worktree: !hasStableEn && worktree,
      docsDir: "docs-en",
      docsLang: "en",
    },
    written,
  );
}

function section(text, heading) {
  const match = text.match(
    new RegExp(
      "^## [^\\n]*" + heading + "[^\\n]*\\n([\\s\\S]*?)(?=^## |$(?![\\s\\S]))",
      "im",
    ),
  ) ?? text.match(new RegExp('<a id="' + heading.replaceAll(" ", "-") + '"></a>\\s*## [^\\n]*\\n([\\s\\S]*?)(?=^## |$(?![\\s\\S]))', "im"));
  if (!match) throw Error("Missing Markdown section: " + heading);
  return match[1].replace(/^<a id="[^"]+"><\/a>\s*$/gm, "").trim();
}
function render(text, rewrite) {
  const tokens = markdown.parse(text, {});
  for (const token of tokens)
    for (const part of token.children ?? []) {
      if (part.type === "link_open")
        part.attrSet("href", rewrite(part.attrGet("href")));
    }
  return markdown.renderer.render(tokens, markdown.options, {});
}

// PRIVACY.md is English with no language sections (a Chinese translation
// follows at release); a "## 简体中文"-style section is used when it exists.
export function renderPrivacy(markdownText, heading) {
  let text;
  try {
    text = section(markdownText, heading);
  } catch {
    if (heading !== "English") return null;
    // The whole policy below its title, its own headings one level down.
    text = markdownText.replace(/^# [^\n]*\n/, "").replace(/^(#{2,5}) /gm, "#$1 ").trim();
  }
  // The policy's links into docs/ open the same document on the site.
  return render(text, href => href.replace(/^docs\/([^#]+)\.md/, "/docs/$1/"));
}

// Release notes of the published versions, newest first, as each language's
// changelog/<locale>.md reads at the stable tag: each version's intro and its
// groups of labelled entries, in plain text for summaries and as HTML with links.
const plain = (text) =>
  text
    .replace(/\[([^\]]*)\]\([^)]*\)/g, "$1")
    .replace(/\*\*([^*]+)\*\*/g, "$1")
    .replace(/`([^`]+)`/g, "$1")
    .trim();
// The section headings of each kind in every language, shared with the app and
// scripts/release.mjs. Reverts and other sections read as "other".
// Named by components/landing/HeroLive.tsx.
const demoLogos = ["php", "mariadb", "apache", "laravel", "wordpress", "phpmyadmin", "nextdotjs", "vite", "claude", "openai", "cursor", "googlegemini", "meta", "mistralai", "qwen"];
const changelogConf = JSON.parse(await readFile(join(root, "resources/changelog.json"), "utf8"));
const groupKinds = ["feature", "fix", "performance", "breaking", "upgrade", "known"].map((kind) => [
  kind,
  new Set(Object.values(changelogConf.sections[kind]).flat().map((name) => name.toLowerCase())),
]);
function inline(text, rewrite) {
  const tokens = markdown.parseInline(text, {});
  for (const token of tokens)
    for (const part of token.children ?? [])
      if (part.type === "link_open") part.attrSet("href", rewrite(part.attrGet("href")));
  return markdown.renderer.render(tokens, markdown.options, {});
}
export function releaseNotes(text, tag) {
  const rewrite = (href) =>
    /^[a-z]+:/i.test(href) || href.startsWith("#") ? href : repo + "/blob/" + tag + "/" + href;
  return text
    .replace(/\r\n/g, "\n")
    .split(/^## /m)
    .slice(1)
    .map((part) => {
      const [head, ...lines] = part.split("\n");
      const match = /^\[?(\d+\.\d+\.\d+)\]?(?:\(([^)]*)\))?\s+-\s+(\d{4}-\d{2}-\d{2})/.exec(head);
      if (!match) throw Error("Unreadable changelog heading: " + head);
      const intro = [],
        groups = [];
      let notice = "",
        group = null;
      for (const line of lines) {
        const heading = /^### (.+)$/.exec(line);
        const item = /^[-*] (?:\*\*([^*]+)\*\*\s*[：:]\s*)?(.+)$/.exec(line);
        if (heading) {
          const title = heading[1].trim();
          groups.push((group = { title, kind: groupKinds.find(([, names]) => names.has(title.toLowerCase()))?.[0] ?? "other", items: [] }));
        } else if (group && item) group.items.push({ label: item[1]?.trim() ?? "", md: item[2] });
        else if (group && /^\s+\S/.test(line) && group.items.length) group.items.at(-1).md += " " + line.trim();
        else if (!group && line.trim())
          // A paragraph in bold alone is a notice, such as a withdrawn release.
          if (/^\*\*[^*]+\*\*$/.test(line.trim())) notice = plain(line);
          else intro.push(line.trim());
      }
      return {
        version: match[1],
        date: match[3],
        compare: match[2] ?? "",
        notice,
        withdrawn: /撤回|withdrawn/i.test(notice),
        intro: plain(intro.join(" ")),
        introHtml: intro.length ? inline(intro.join(" "), rewrite) : "",
        groups: groups.map((g) => ({
          ...g,
          items: g.items.map(({ label, md }) => ({ label, text: plain(md), html: inline(md, rewrite) })),
        })),
      };
    });
}

// Every language's release notes by site language: its changelog at the stable
// tag (tags before the changelog/ folder have the Chinese and English ones at
// the repository root). A language the tag has no edition of takes its entries
// for the released versions from the development commit, so a translation
// shows before the next release; one without any is left out, and the site
// shows the source language instead. Withdrawn releases are those of the
// Chinese changelog.
async function changelogs(release, at) {
  const legacy = { "zh-CN": "CHANGELOG.md", "en-US": "CHANGELOG.en.md" };
  const files = (ref) =>
    new Set(git(["ls-tree", "-r", "--name-only", ref, "--", "changelog", ...Object.values(legacy)]).toString().split("\n"));
  const stable = files(release.tag);
  const development = at.worktree ? null : files(at.ref);
  const atStable = (locale) => {
    const file = [`changelog/${locale}.md`, legacy[locale]].find((name) => name && stable.has(name));
    return file ? fileAt(release.tag, file).toString() : null;
  };
  const atDevelopment = async (locale) => {
    const file = `changelog/${locale}.md`;
    if (at.worktree) return readFile(join(root, file), "utf8").catch(() => null);
    return development.has(file) ? fileAt(at.ref, file).toString() : null;
  };
  const source = releaseNotes(atStable("zh-CN"), release.tag);
  const released = new Set(source.map((note) => note.version));
  const withdrawn = new Set(source.filter((note) => note.withdrawn).map((note) => note.version));
  // The released entries alone: the development commit may hold one written ahead of a release.
  const releasedOnly = (text) =>
    text
      .replace(/\r\n/g, "\n")
      .split(/^(?=## )/m)
      .filter((part, i) => i === 0 || released.has(/^## \[?([^\]\s(]+)/.exec(part)?.[1]))
      .join("");
  const result = {};
  for (const { id, tag } of languages) {
    const text = atStable(tag) ?? (await atDevelopment(tag).then((dev) => dev && releasedOnly(dev)));
    if (!text) continue;
    result[id] = releaseNotes(text, release.tag).map((note) => ({ ...note, withdrawn: withdrawn.has(note.version) }));
  }
  return result;
}

// GitHub's figures for the repository, fetched at most hourly; without the
// network the last ones fetched stand in, and the pages leave them out when
// there are none.
async function repository() {
  const cache = join(workDir, "cache");
  let cached = null;
  try {
    cached = JSON.parse(await readFile(join(cache, "repository.json"), "utf8"));
  } catch {}
  if (cached && Date.now() - Date.parse(cached.checked) < 3600000) return cached;
  try {
    const stats = await repositoryStats();
    await putIfChanged(cache, "repository.json", JSON.stringify(stats));
    return stats;
  } catch (error) {
    console.warn("[website] GitHub repository figures unavailable: " + error.message);
    return cached;
  }
}

// A README's relative link as a repository path (the translations live in
// readme/ and link ../docs/…); addresses and fragments stay as they are.
const fromReadme = (readmeFile, href) =>
  /^([a-z][\w+.-]*:|#|\/)/i.test(href) ? href : posix.normalize(posix.join(posix.dirname(readmeFile), href));

export async function prepareContent(release, { worktree = !process.env.ARGUS_DOCS_DEV_REF } = {}) {
  const written = new Set();
  const writtenEn = new Set();
  const assetsWritten = new Set();
  const putAsset = async (rel, data) => {
    await putIfChanged(assetsDir, rel, data);
    assetsWritten.add(join(assetsDir, rel));
  };
  const editions = [
    await prepareStableEdition(written, release),
    await prepareDevelopmentEdition(written, worktree),
  ];
  const editionsEn = [
    await prepareEnglishStableEdition(writtenEn, release, worktree),
    await prepareEnglishDevelopmentEdition(writtenEn, worktree),
  ];
  const docs = editions[1];
  const docsEn = editionsEn[1];
  // The READMEs link documents by their repository paths; routes are keyed by page keys (sourceDir).
  const byFile = (edition) =>
    Object.fromEntries(Object.entries(edition.routes).map(([key, route]) => [edition.dir + key.slice(edition.keyDir.length), route]));
  const allRoutes = { ...byFile(docs), ...byFile(docsEn) };
  // The download page and the English capture describe the build about to ship, as main does.
  const at = { ref: docs.ref, worktree };
  const privacy = await readFile(join(root, "PRIVACY.md"), "utf8");
  const translations = {};
  const privacyEnglish = renderPrivacy(privacy, "English");
  // TERMS.md is English for every language; its links to the policy and the legal page stay on the site.
  const terms = (await readFile(join(root, "TERMS.md"), "utf8")).replace(/^# [^\n]*\n/, "").trim();
  const privacyChinese = JSON.parse(await readFile(join(websiteRoot, "src/locales/privacy/zh.json"), "utf8"));
  for (const { id: lang, readme: readmeFile, requirements: heading } of languages) {
    const en = lang === "en";
    const prefix = en ? "" : "/" + lang;
    const readme = (await source(at, readmeFile)).toString();
    const requirements = section(readme, heading);
    if (!requirements.trim()) throw Error("Missing system requirements: " + readmeFile);
    const messages = ["zh", "en"].includes(lang) ? {} : JSON.parse(await readFile(join(websiteRoot, "src/locales", lang + ".json"), "utf8"));
    translations[lang] = {
      operatingSystem:
        requirements
          .match(/^[-*]\s+\*\*[^*]+\*\*\s*[:：]\s*(.+)$/m)?.[1]
          ?.trim() ?? "Windows x64 / ARM64",
      requirements: render(requirements, (link) => {
        const href = fromReadme(readmeFile, link);
        const [target, fragment] = href.split("#");
        return allRoutes[target]
          ? allRoutes[target] + (fragment ? "#" + fragment : "")
          : href;
      }),
      privacy: labelTables(lang === "zh" ? (renderPrivacy(privacy, "简体中文") ?? translateHtml(privacyEnglish, privacyChinese)) : en ? privacyEnglish : translateHtml(privacyEnglish, messages)),
      terms: render(terms, (href) =>
        href.startsWith("PRIVACY.md") ? prefix + "/privacy/" : href.replace(/^https:\/\/hask\.one\//, prefix + "/"),
      ),
      signing: render(section(readme, "code signing policy"), (link) => {
        const href = fromReadme(readmeFile, link);
        return href.startsWith("PRIVACY.md") ? prefix + "/privacy/" : href;
      }),
    };
  }
  await putAsset("brand.svg", await readFile(join(root, "brands", brandName, brand.logo)));
  // What the pages show of the brand: names, links and the upstream credit.
  // The addresses derived in release.mjs travel with it, so pages never import the build scripts.
  const { updates: _updates, ...shown } = brand;
  const dots = (await readFile(join(root, "brands", brandName, "dots.txt"), "utf8")).split(/\r?\n/).filter(Boolean);
  await putIfChanged(contentDir, "brand.json", JSON.stringify({ ...shown, dots, links: { repo, origin, downloadOrigin } }, null, 2));
  // The logos the home page's live demo draws, as the shapes in resources/logos/.
  const logos = {};
  for (const name of demoLogos) {
    const svg = await readFile(join(root, "resources/logos", name + ".svg"), "utf8");
    logos[name] = [...svg.matchAll(/<path[^>]*\sd="([^"]+)"/g)].map((match) => match[1]).join("");
    if (!logos[name] || !svg.includes('viewBox="0 0 24 24"')) throw Error(`resources/logos/${name}.svg is not a 24 × 24 drawing of paths`);
  }
  await putIfChanged(contentDir, "logos.json", JSON.stringify(logos));
  // Browsers ask for /favicon.ico regardless of the declared icon.
  await putIfChanged(join(websiteRoot, "public"), "favicon.ico", await readFile(join(root, "brands", brandName, "icons", "icon.ico")));
  await putAsset(
    "geist-license.txt",
    await readFile(new URL("./LICENSE", import.meta.resolve("@fontsource-variable/geist"))),
  );
  // The pictures of link previews, drawn by social.mjs, and the logo as search engines take it.
  const social = join(websiteRoot, "src/images/social");
  for (const name of await readdir(social)) await putAsset(name, await readFile(join(social, name)));
  await putAsset("icon-512.png", await sharp(join(root, "brands", brandName, brand.logo), { density: 600 }).resize(512, 512).png().toBuffer());
  const contact = JSON.parse(
    await readFile(join(websiteRoot, "public-settings.json"), "utf8"),
  ).emailRoutingVerified;
  // Root folders are listed in the order of the switcher.
  await putIfChanged(contentDir, "docs/meta.json", JSON.stringify({ title: "文档", pages: editions.map((e) => e.folder) }, null, 2));
  written.add(join(contentDir, "docs/meta.json"));
  await prune(join(contentDir, "docs"), written);
  await putIfChanged(contentDir, "docs-en/meta.json", JSON.stringify({ title: "Documentation", pages: editionsEn.map((e) => e.folder) }, null, 2));
  writtenEn.add(join(contentDir, "docs-en/meta.json"));
  await prune(join(contentDir, "docs-en"), writtenEn);
  const changelog = await changelogs(release, at);
  await prune(assetsDir, assetsWritten);
  // Sponsors live in the repository-level sponsors/ directory (shared with README generation).
  const sponsorsRoot = join(root, "sponsors");
  // The brand lists its sponsors by id; their files stay in sponsors/<id>/.
  const sponsorEntries = JSON.parse(await readFile(join(sponsorsRoot, "sponsors.json"), "utf8")).filter((entry) =>
    brand.sponsors.includes(entry.id),
  );
  const cleanSvg = (raw) =>
    raw
      .replace(/<\?xml[\s\S]*?\?>/gi, "")
      .replace(/<svg\b[^>]*>/i, (tag) =>
        tag.replace(/\s+(?:width|height|role|aria-label)=["'][^"']*["']/gi, ""),
      )
      .trim();
  const sponsorsData = await Promise.all(
    sponsorEntries.map(async (entry) => {
      const dir = join(sponsorsRoot, entry.id);
      const [light, dark, mono] = await Promise.all([
        readFile(join(dir, "light.svg"), "utf8"),
        readFile(join(dir, "dark.svg"), "utf8"),
        readFile(join(dir, "mono.svg"), "utf8"),
      ]);
      return {
        id: entry.id,
        name: entry.name,
        url: entry.url,
        tagline: entry.tagline,
        light: cleanSvg(light),
        dark: cleanSvg(dark),
        mono: cleanSvg(mono),
      };
    }),
  );
  await putIfChanged(contentDir, "sponsors.json", JSON.stringify(sponsorsData, null, 2));
  await putIfChanged(
    contentDir,
    "site.json",
    JSON.stringify(
      {
        format: siteFormat,
        release,
        softwareLanguages: git(["ls-tree", "--name-only", release.tag + ":locales"]).toString().trim().split("\n").filter(tag => /^[a-z]{2}-[A-Z]{2}$/.test(tag)),
        translations,
        editions,
        editionsEn,
        contact,
        changelog,
        repository: await repository(),
      },
      null,
      2,
    ),
  );
  return { editions };
}
