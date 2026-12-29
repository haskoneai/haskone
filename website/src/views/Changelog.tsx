import { copyFor, localize } from "@/lib/site-i18n";
import { longDate } from "@/lib/releases";
import { DownloadButton } from "@/components/site/DownloadButton";
import { CopyButton } from "@/components/site/CopyButton";
import { Icon } from "@/components/site/Icon";
import { KindFilter } from "@/components/site/KindFilter";
import { SiteFrame } from "@/components/site/SiteFrame";
import { VersionNav } from "@/components/site/VersionNav";
import { pageMetadata } from "@/lib/page";
import { changelogLanguage, localized, origin, released, repo, site, text, type Language, type ReleaseNote } from "@/lib/site";
import { languageInfo } from "@/lib/languages";
import { changelogPath, productOf, products, type ProductId } from "@/lib/products";
import { brand } from "@/lib/brand";

// A release's notice, intro and groups of entries; new features as cards.
function ReleaseBody({ note, lang }: { note: ReleaseNote; lang: Language }) {
  return (
    <div lang={languageInfo(changelogLanguage(lang)).tag} className="release-content">
      {note.notice && (
        <p className="cl-notice">
          <Icon name="alert" size={16} />
          {note.notice}
        </p>
      )}
      {note.introHtml && <p className="cl-intro" dangerouslySetInnerHTML={{ __html: note.introHtml }} />}
      {note.groups.map((group) => (
        <section key={group.title} className={"cl-group is-" + group.kind} data-rise="">
          <h3>
            <span className="cl-kind">{group.title}</span>
            <small className="figures">{group.items.length}</small>
          </h3>
          <ul className={group.kind === "feature" ? "cl-cards" : "cl-items"}>
            {group.items.map((item, j) => (
              <li key={j}>
                {item.label && <b>{item.label}</b>}
                <span dangerouslySetInnerHTML={{ __html: item.html }} />
              </li>
            ))}
          </ul>
        </section>
      ))}
    </div>
  );
}

// Every release from the changelog files, newest first: the version index on
// the side, each release with its intro and its groups of entries.
const copy = {
  zh: {
    title: "{name} 更新日志",
    description: "{name} 各版本的新功能、修复、性能改进与升级提示，取自项目的更新日志。",
    h1: "更新日志",
    download: "下载",
    rss: "订阅发布",
    releases: "GitHub Releases",
    index: "版本",
    latest: "最新",
    withdrawn: "已撤回",
    page: "发布页",
    compare: "与上一版比较",
    filter: "按类别筛选",
    all: "全部",
    copyLink: "复制此版本的链接",
    copied: "已复制链接",
    facts: (count: number, first: string) => [`${count} 个版本`, `首个版本发布于 ${first}`],
    products: "按产品查看更新日志",
    shipsIn: "{name} 目前随 {product} 发布，它的改动列在 {product} 的版本下。",
    none: "{name} 还没有改动记录。",
  },
  en: {
    title: "{name} changelog",
    description: "New features, fixes, performance work and upgrade notes in each {name} release, from the project's changelog.",
    h1: "Changelog",
    download: "Download",
    rss: "Subscribe",
    releases: "GitHub Releases",
    index: "Versions",
    latest: "Latest",
    withdrawn: "Withdrawn",
    page: "Release page",
    compare: "Compare with previous",
    filter: "Filter by kind",
    all: "All",
    copyLink: "Copy a link to this release",
    copied: "Link copied",
    facts: (count: number, first: string) => [count === 1 ? "One release" : `${count} releases`, `First released ${first}`],
    products: "Changelog by product",
    shipsIn: "{name} ships with {product} for now, so its changes are listed under {product}'s versions.",
    none: "{name} has no changes listed yet.",
  },
};

const named = (template: string, name: string) => template.replaceAll("{name}", name);

/** A product's changelog title, "hask changelog" and the like. */
export const changelogTitle = (lang: Language, product: ProductId) => named(copyFor(lang, copy).title, productOf(lang, product).name);

export const changelogMetadata = (lang: Language, product: ProductId = "haskone") => {
  const t = copyFor(lang, copy),
    name = productOf(lang, product).name;
  return pageMetadata({ lang, path: changelogPath(product), title: named(t.title, name), description: named(t.description, name) });
};

// Another product's entries are the app's entries labelled with its name (the
// label is the product name in every language), without the label or the
// app's own intro; releases with none are left out.
function entriesOf(notes: ReleaseNote[], name: string): ReleaseNote[] {
  return notes.flatMap((note) => {
    const groups = note.groups
      .map((group) => ({ ...group, items: group.items.filter((item) => item.label === name).map((item) => ({ ...item, label: "" })) }))
      .filter((group) => group.items.length);
    return groups.length ? [{ ...note, intro: "", introHtml: "", groups }] : [];
  });
}

// The products as tabs, each linking its own changelog.
function ProductTabs({ lang, current, label }: { lang: Language; current: ProductId; label: string }) {
  return (
    <nav className="cl-products" aria-label={label}>
      {products(lang).map((product) => (
        <a
          key={product.id}
          href={localized(lang, changelogPath(product.id))}
          aria-current={product.id === current ? "page" : undefined}
        >
          {product.name}
        </a>
      ))}
    </nav>
  );
}

export function Changelog({ lang, product = "haskone" }: { lang: Language; product?: ProductId }) {
  const t = copyFor(lang, copy),
    own = productOf(lang, product),
    path = changelogPath(product),
    notes = product === "haskone" ? site.changelog[lang] : entriesOf(site.changelog[lang], own.name),
    r = site.release;
  const first = notes.at(-1);
  // The kinds of entries in any release, new features first, with their
  // titles and how many entries each has across all releases.
  const kinds = new Map<string, { kind: string; title: string; count: number }>();
  for (const note of notes)
    for (const group of note.groups) {
      const known = kinds.get(group.kind) ?? { kind: group.kind, title: group.title, count: 0 };
      known.count += group.items.length;
      kinds.set(group.kind, known);
    }
  const order = ["feature", "fix", "performance", "breaking", "upgrade", "known", "other"];
  const options = [...kinds.values()].sort((a, b) => order.indexOf(a.kind) - order.indexOf(b.kind));
  const total = options.reduce((sum, k) => sum + k.count, 0);
  const kindsOf = (note: ReleaseNote) => [...new Set(note.groups.map((g) => g.kind))].join(" ");
  return (
    <SiteFrame lang={lang} path={path} title={named(t.title, own.name)}>
      <div className="site-wrap changelog">
        <header className="cl-head">
          <h1>{t.h1}</h1>
          <ProductTabs lang={lang} current={product} label={t.products} />
          {product !== "haskone" && (
            <p className="cl-ships">
              {(notes.length ? t.shipsIn : t.none).replaceAll("{name}", own.name).replaceAll("{product}", brand.productName)}
            </p>
          )}
          {lang !== changelogLanguage(lang) && <p className="release-language">{localize(lang, changelogLanguage(lang) === "zh" ? "Release notes are shown in Simplified Chinese." : "Release notes are shown in English.")}</p>}
          <ul className="cl-facts figures">
            {notes.length > 0 && t.facts(notes.length, first ? longDate(first.date, lang) : "").map((fact) => (
              <li key={fact}>{fact}</li>
            ))}
          </ul>
          <div className="cl-actions">
            <DownloadButton
              primary
              href={r.files.installer?.url}
              arm64={r.files.installerArm64?.url}
              page={localized(lang, "/download/")}
              started={text[lang].started}
            >
              {t.download}{released ? " " + r.tag : ""}
            </DownloadButton>
            {repo && (
              <>
                <a className="btn" href={repo + "/releases.atom"}>
                  <Icon name="rss" size={16} />
                  {t.rss}
                </a>
                <a className="btn" href={repo + "/releases"}>
                  <Icon name="github" size={16} />
                  {t.releases}
                </a>
              </>
            )}
          </div>
        </header>

        <div className="cl-body">
          <VersionNav
            label={t.index}
            versions={notes.map((note) => ({
              id: "v" + note.version,
              version: note.version,
              date: longDate(note.date, lang),
              note: note.withdrawn ? t.withdrawn : undefined,
              kinds: kindsOf(note),
            }))}
          />
          <div className="cl-main">
          <KindFilter label={t.filter} options={[{ kind: "", title: t.all, count: total }, ...options]} />
          <div className="cl-list">
            {notes.map((note, i) => (
              <article
                key={note.version}
                id={"v" + note.version}
                className={"cl-release" + (note.withdrawn ? " is-withdrawn" : "")}
                data-kinds={kindsOf(note)}
              >
                <header className="cl-release-head" data-rise="">
                  <h2>
                    <a href={"#v" + note.version} className="figures">
                      v{note.version}
                    </a>
                  </h2>
                  {i === 0 && <span className="release-badge">{t.latest}</span>}
                  {note.withdrawn && <span className="release-badge is-muted">{t.withdrawn}</span>}
                  <time dateTime={note.date}>{longDate(note.date, lang)}</time>
                  <CopyButton
                    className="cl-copy"
                    icon="link"
                    text={origin + localized(lang, path) + "#v" + note.version}
                    label={t.copyLink}
                    done={t.copied}
                  />
                  <span className="cl-links">
                    {repo && (
                      <a href={repo + "/releases/tag/v" + note.version}>
                        {t.page} <Icon name="external" size={13} />
                      </a>
                    )}
                    {note.compare && (
                      <a href={note.compare}>
                        {t.compare} <Icon name="external" size={13} />
                      </a>
                    )}
                  </span>
                </header>
                <ReleaseBody note={note} lang={lang} />
              </article>
            ))}
          </div>
          </div>
        </div>
      </div>
    </SiteFrame>
  );
}
