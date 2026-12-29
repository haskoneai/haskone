import { posix } from "node:path";
import { pathOf, type DocsPage } from "./source";
import { development, developmentEn, origin, repo, socialImage, stable, stableEn, type Edition } from "./site";
import { brand } from "./brand";

export type DocsLang = "zh" | "en";

export const docsLangOf = (page: DocsPage): DocsLang =>
  page.data.source.startsWith("docs-en/") ? "en" : "zh";

export const editionOf = (page: DocsPage, docsLang: DocsLang = docsLangOf(page)): Edition => {
  const isDev = page.slugs[0] === "dev";
  if (docsLang === "en") return isDev ? developmentEn : stableEn;
  return isDev ? development : stable;
};

// Documents link to each other and to repository files with paths relative to
// their place in the repository (`file`, page.data.file). Other documents open
// in the same edition; any other file opens on GitHub at the commit the
// edition was built from, or nowhere (undefined) while the brand names no
// repository.
export function resolveHref(edition: Edition, file: string, href?: string) {
  if (!href || /^(?:[a-z][\w+.-]*:|\/|#)/i.test(href)) return href;
  const [target, hash] = href.split(/#(.*)/s);
  const resolved = posix.normalize(posix.join(posix.dirname(file), decodeURIComponent(target)));
  // Routes are keyed by the upstream names of the pages (Edition.keyDir).
  const key = resolved.startsWith(edition.dir + "/") ? edition.keyDir + resolved.slice(edition.dir.length) : null;
  const route = key === null ? undefined : edition.routes[key];
  if (route === undefined && !repo) return undefined;
  return (
    (route ?? repo + "/blob/" + edition.ref + "/" + resolved.replace(/\/$/, "")) +
    (hash ? "#" + hash : "")
  );
}

export const markdownUrl = (page: DocsPage, docsLang: DocsLang = docsLangOf(page)) =>
  "/llms.mdx" + pathOf(page, docsLang) + "content.md";

// A development page that the stable edition also has points search engines
// at the stable one, which describes the released version; pages only in
// development stand on their own until the next release.
export const canonicalPath = (page: DocsPage, docsLang: DocsLang = docsLangOf(page)) => {
  const isDev = page.slugs[0] === "dev";
  const stableEdition = docsLang === "en" ? stableEn : stable;
  return (isDev && stableEdition.routes[page.data.source]) || pathOf(page, docsLang);
};

// The description of an edition's home, as its subtitle reads.
export const editionSummary = (edition: Edition, docsLang: DocsLang = "zh") => {
  if (docsLang === "en") {
    return edition === developmentEn
      ? "Latest documentation on the main branch, including unreleased changes."
      : `${brand.productName} documentation: set up local sites, AI models and tools, read what your PC does, and build ${brand.productName} yourself.`;
  }
  return edition === development
    ? "main 分支上的最新文档，包含尚未发布的改动。"
    : `${brand.productName} 文档：设置本地网站、AI 模型与工具，查看电脑的运行情况，以及自行构建。`;
};

export const isDocsHome = (page: DocsPage) =>
  page.data.source === "docs/README.md" || page.data.source === "docs-en/README.md";

export const pageDescription = (page: DocsPage, docsLang: DocsLang = docsLangOf(page)) =>
  isDocsHome(page) ? editionSummary(editionOf(page, docsLang), docsLang) : page.data.description;

// The page's Markdown below its title, for language models and "Copy Markdown":
// links resolved to absolute addresses, headings without the [#id] that sets their anchors,
// and a <picture> (an image for each theme) as its light image.
export async function markdownBody(page: DocsPage, docsLang: DocsLang = docsLangOf(page)) {
  const edition = editionOf(page, docsLang);
  return (await page.data.getText("processed"))
    .replace(/^(#{1,6} .*?) \[#[^\]\n]+\]$/gm, "$1")
    .replace(/<picture>\s*<source [^>]*>\s*<img src="([^"]+)" alt="([^"]*)">\s*<\/picture>/g, "![$2]($1)")
    .replace(/(!\[[^\]\n]*)?(\]\()([^)\s]+)(\))/g, (_, image = "", open, href: string, close) => {
      let resolved = resolveHref(edition, page.data.file, href) ?? href;
      if (resolved.startsWith("#")) resolved = pathOf(page, docsLang) + resolved;
      // An image links to the file itself rather than its page on GitHub.
      if (image) resolved = resolved.replace(repo + "/blob/", repo + "/raw/");
      return image + open + (resolved.startsWith("/") ? origin + resolved : resolved) + close;
    });
}

export function articleSchema(page: DocsPage, docsLang: DocsLang = docsLangOf(page)) {
  const url = origin + pathOf(page, docsLang);
  return {
    "@context": "https://schema.org",
    "@type": "TechArticle",
    "@id": url + "#article",
    headline: page.data.heading,
    description: pageDescription(page, docsLang),
    url,
    inLanguage: docsLang === "en" ? "en-US" : "zh-CN",
    dateModified: page.data.updated || undefined,
    image: origin + socialImage(docsLang),
    author: { "@id": origin + "/#organization" },
    publisher: { "@id": origin + "/#organization" },
    isPartOf: { "@id": origin + "/#website" },
    about: { "@id": origin + "/#software" },
  };
}

export function pageTitle(page: DocsPage, docsLang: DocsLang = docsLangOf(page)) {
  const edition = editionOf(page, docsLang);
  if (docsLang === "en") {
    const name = isDocsHome(page) ? `${brand.productName} Docs` : page.data.heading;
    return name + (edition === developmentEn ? " · Development" : "") + (name === `${brand.productName} Docs` ? "" : ` · ${brand.productName} Docs`);
  }
  const name = isDocsHome(page) ? `${brand.productName} 文档` : page.data.heading;
  return name + (edition === development ? " · 开发版" : "") + (name === `${brand.productName} 文档` ? "" : ` · ${brand.productName} 文档`);
}

export function breadcrumbSchema(page: DocsPage, docsLang: DocsLang = docsLangOf(page)) {
  const edition = editionOf(page, docsLang);
  const items = [
    { name: brand.productName, item: origin + (docsLang === "en" ? "/" : "/zh/") },
    { name: edition.label, item: origin + edition.base },
  ];
  if (!isDocsHome(page))
    items.push({ name: page.data.heading, item: origin + pathOf(page, docsLang) });
  return {
    "@context": "https://schema.org",
    "@type": "BreadcrumbList",
    itemListElement: items.map((entry, i) => ({ "@type": "ListItem", position: i + 1, ...entry })),
  };
}
