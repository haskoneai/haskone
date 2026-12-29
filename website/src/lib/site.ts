import data from "../../content/site.json";
import { brand } from "./brand";

// Derived by scripts/release.mjs from the brand and written with it by scripts/content.mjs.
const { downloadOrigin, origin, repo } = brand.links;
import { languages, localized, notesLanguage, languageInfo, type Language } from "./languages";
import { withLanguages } from "./site-i18n";

export { downloadOrigin, origin, repo };

export type { Language } from "./languages";
export { localized } from "./languages";
export type Policy = "privacy" | "terms" | "legal" | "signing" | "security";
export const policies: Policy[] = ["privacy", "terms", "legal", "signing", "security"];
interface Download {
  name: string;
  size: number;
  sha256: string;
  url: string;
  upstream: string;
}
export interface DocLink {
  label: string;
  file: string;
  path: string;
  note: string;
  /** The page's own pages, a folder in the sidebar (scripts/content.mjs). */
  children?: DocLink[];
}

/** A chapter's pages in reading order, each followed by its own pages. */
export const chapterPages = (items: DocLink[]) => items.flatMap((item) => [item, ...(item.children ?? [])]);
interface Snapshot {
  softwareLanguages: string[];
  release: {
    version: string;
    tag: string;
    published: string;
    beta: string;
    files: {
      installer: Download;
      portable: Download;
      installerArm64?: Download;
      portableArm64?: Download;
    };
  };
  translations: Record<
    Language,
    {
      operatingSystem: string;
      requirements: string;
      signing: string;
      privacy: string;
      terms: string;
    }
  >;
  editions: Edition[];
  editionsEn?: Edition[];
  contact: boolean;
  // Each language that has release notes; the others fall back to changelogLanguage.
  changelog: Partial<Record<Language, ReleaseNote[]>>;
  // GitHub's figures, absent when they could not be fetched.
  repository: { stars: number; forks: number; releases: number; downloads: number; checked: string } | null;
}
// One release of the changelog: plain text for summaries, HTML (links kept) for the full notes.
export interface ReleaseNote {
  version: string;
  date: string;
  // GitHub's comparison with the previous release; empty for the first.
  compare: string;
  notice: string;
  withdrawn: boolean;
  intro: string;
  introHtml: string;
  groups: {
    title: string;
    kind: "feature" | "fix" | "performance" | "breaking" | "upgrade" | "known" | "other";
    items: { label: string; text: string; html: string }[];
  }[];
}
export interface Edition {
  id: "stable" | "dev";
  label: string;
  note: string;
  ref: string;
  base: string;
  folder: string;
  // The repository folder the pages were read from, and the folder their keys
  // (routes, page.data.source) name: docs-zh/ and docs/ for Chinese, docs/ and
  // docs-en/ for English (scripts/content.mjs, sourceDir).
  dir: string;
  keyDir: string;
  routes: Record<string, string>;
  nav: { label: string; items: DocLink[] }[];
}
// Written by scripts/content.mjs; raise siteFormat there when this shape changes.
if (data.format !== 9)
  throw Error("content/site.json is from an older version of the website scripts. Restart start-website.bat.");
const snapshot = data as unknown as Snapshot;
// The language a page's release notes are in: its own changelog, or the
// source language's when the release has no edition in it.
export const changelogLanguage = (lang: Language): Language =>
  snapshot.changelog[lang]?.length ? lang : notesLanguage(lang);
export const site = {
  ...snapshot,
  changelog: Object.fromEntries(languages.map(({ id }) => [id, snapshot.changelog[changelogLanguage(id)]])) as Record<Language, ReleaseNote[]>,
  translations: Object.fromEntries(languages.map(({ id }) => [id, snapshot.translations[id] ?? snapshot.translations[notesLanguage(id)]])) as Snapshot["translations"],
};
export const [stable, development] = site.editions;
export const [stableEn, developmentEn] = site.editionsEn ?? site.editions;
export const docsEditionsFor = (lang: Language) =>
  lang === "zh" || lang === "zh-TW"
    ? { stable, development }
    : { stable: stableEn, development: developmentEn };
export const docsBaseFor = (lang: Language) => docsEditionsFor(lang).stable.base;
/** False until the brand publishes its first release (scripts/release.mjs `unreleased`). */
export const released = !(site.release as { unreleased?: boolean }).unreleased;
// The development base is nested inside the stable one; the last match is the closest.
export const editionOf = (path: string) =>
  site.editions.findLast((edition) => path.startsWith(edition.base)) ?? stable;
export const text = withLanguages({
  zh: {
    home: "首页",
    docs: "文档",
    download: "下载",
    changelog: "更新日志",
    started: "下载已开始",
    install: "下载 Windows 版",
    skip: "跳到正文",
    privacy: "隐私政策",
    legal: "法律声明",
    terms: "使用条款",
    products: "产品",
    signing: "代码签名策略",
    security: "安全报告",
    contact: "联系维护者",
    questions: "常见问题",
    source: "源代码",
    language: "语言",
    search: "搜索文档",
    theme: "主题",
    themeOptions: { light: "浅色", dark: "深色" },
  },
  en: {
    home: "Home",
    docs: "Docs",
    download: "Download",
    changelog: "Changelog",
    started: "Download started",
    install: "Download for Windows",
    skip: "Skip to content",
    privacy: "Privacy",
    legal: "Legal",
    terms: "Terms of use",
    products: "Products",
    signing: "Code signing policy",
    security: "Security",
    contact: "Contact",
    questions: "FAQ",
    source: "Source code",
    language: "Language",
    search: "Search docs",
    theme: "Theme",
    themeOptions: { light: "Light", dark: "Dark" },
  },
});
// What the product is: the home page's head tags and lead, the structured data and llms.txt.
export const about = withLanguages({
  zh: {
    title: "{product} · 快速的本地网站服务器",
    description:
      "免费开源的本地服务器：Apache 或 Nginx、PHP 与 MariaDB 或 MySQL，每个项目一个 .test 地址，并内置系统监控与本地 AI。先支持 Windows，其他系统随后推出。",
    lead: "{product} 是一个快速的本地 Web 开发环境。网站服务器、PHP 与数据库一键启动，每个项目都有自己的地址，启动失败时直接告诉你原因。内置的系统监控让进程、性能与历史一目了然，本地 AI 则在你自己的电脑上运行模型。",
  },
  en: {
    title: "{product} · Fast local web server",
    description:
      "Free, open-source local server: Apache or Nginx, PHP and MariaDB or MySQL, a .test address for every project, with a system monitor and local AI built in. Windows first, more systems to follow.",
    lead: "{product} is a fast local web development environment. Start the web server, PHP and the database with one click, give every project its own address, and learn why when something will not start. A built-in system monitor shows processes, performance and their history, and local AI runs models on your own computer.",
  },
});
export const jsonLd = (data: unknown) =>
  JSON.stringify(data).replaceAll("<", "\\u003c");
export const sourceFor = (lang: Language) => languageInfo(lang).tag;
export const mebibytes = (bytes: number) => (bytes / 1048576).toFixed(1);
// The withdrawn releases are left out; the last entry is the first release.
export const releases = (lang: Language) => site.changelog[lang].filter((note) => !note.withdrawn);
/** The link preview of a language (scripts/social.mjs). */
export const socialImage = (lang: Language) => `/assets/social-${lang}.jpg`;
// Who publishes the site and the app; search engines take the logo from it.
export const organizationSchema = {
  "@context": "https://schema.org",
  "@type": "Organization",
  "@id": origin + "/#organization",
  name: brand.productName,
  url: origin + "/",
  logo: { "@type": "ImageObject", url: origin + "/assets/icon-512.png", width: 512, height: 512 },
  ...(repo ? { sameAs: [repo] } : {}),
};
// The same entity on every page that describes it; the home page adds its features.
export function softwareSchema(lang: Language, features?: string[]) {
  const { release } = site;
  return {
    "@context": "https://schema.org",
    "@type": "SoftwareApplication",
    "@id": origin + "/#software",
    name: brand.productName,
    url: origin + localized(lang),
    description: about[lang].description,
    image: origin + "/assets/brand.svg",
    screenshot: origin + socialImage(lang),
    publisher: { "@id": origin + "/#organization" },
    applicationCategory: "UtilitiesApplication",
    operatingSystem: site.translations[lang].operatingSystem,
    inLanguage: site.softwareLanguages,
    ...(released ? { softwareVersion: release.version } : {}),
    datePublished: releases(lang).at(-1)?.date,
    dateModified: release.published.slice(0, 10),
    ...(released ? { downloadUrl: release.files.installer.url } : {}),
    installUrl: origin + localized(lang, "/download/"),
    ...(released ? { fileSize: mebibytes(release.files.installer.size) + " MiB" } : {}),
    releaseNotes: origin + localized(lang, "/changelog/"),
    softwareHelp: { "@type": "CreativeWork", url: origin + docsBaseFor(lang) },
    featureList: features,
    license: (repo || brand.upstream.repository) + "/blob/" + (repo ? release.tag : "main") + "/LICENSE",
    isAccessibleForFree: true,
    ...(repo ? { sameAs: [repo] } : {}),
    offers: { "@type": "Offer", price: "0", priceCurrency: "USD" },
  };
}
