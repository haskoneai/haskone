import { copyFor, localize } from "@/lib/site-i18n";
import { brand, brandLogo, contactHref } from "@/lib/brand";
import { docsEditionsFor, localized, released, repo, site, text, type Language } from "@/lib/site";
import { productPath, products } from "@/lib/products";
import { scopeSvgIds, sponsorName, sponsors, sponsorTagline } from "@/lib/sponsors";
import { SiteLink } from "./SiteLink";

export function Footer({ lang = "zh" }: { lang?: Language }) {
  const t = text[lang],
    en = lang !== "zh";
  const { stable: docsStable, development: docsDev } = docsEditionsFor(lang);
  const guideGroup = docsStable.nav.find((group) => group.label === "使用指南" || group.label === "User guide") ?? docsStable.nav[0];
  const columns = localize(lang, [
    {
      title: t.products,
      links: [
        ...products(lang).map((product): [string, string] => [localized(lang, productPath(product.id)), product.name]),
        [localized(lang, "/products/"), localize(lang, en ? "All products" : "全部产品")],
      ],
    },
    {
      title: brand.productName,
      links: [
        [localized(lang, "/download/"), t.download],
        [localized(lang, "/#faq"), t.questions],
        [localized(lang, "/changelog/"), t.changelog],
      ],
    },
    {
      title: localize(lang, en ? "Documentation" : "文档"),
      links: [
        [docsStable.base, localize(lang, en ? "Stable" : "稳定版") + (released ? " " + site.release.tag : "")],
        [docsDev.base, localize(lang, en ? "Development" : "开发版")],
        [
          guideGroup?.items[0]?.path ?? docsStable.base,
          localize(lang, en ? "User guide" : "使用指南"),
        ],
      ],
    },
    {
      title: localize(lang, en ? "Project" : "项目"),
      links: [
        // Links to the repository wait until the brand names one.
        ...(repo
          ? [
              // The repository, with its stars once the site has read them.
              [repo, site.repository?.stars === undefined ? "GitHub" : `GitHub · ★ ${site.repository.stars.toLocaleString("en-US")}`],
              [repo + "/issues", localize(lang, en ? "Issues" : "问题反馈")],
            ]
          : []),
      ],
    },
    {
      title: localize(lang, en ? "Policies" : "政策"),
      links: [
        [localized(lang, "/privacy/"), t.privacy],
        [localized(lang, "/terms/"), t.terms],
        [localized(lang, "/legal/"), t.legal],
        [localized(lang, "/signing/"), t.signing],
        [localized(lang, "/security/"), t.security],
      ],
    },
  ]);
  return (
    <footer className="site-wrap site-footer">
      <div className="footer-brand">
        <SiteLink lang={lang} className="brand" href={localized(lang)}>
          <img src={brandLogo} width="22" height="22" alt="" />
          {brand.productName}
        </SiteLink>
        <p>
          {localize(lang, en
            ? "Your PC, your local server and your AI tools, in one fast app."
            : "电脑、本地服务器与 AI 工具，集于一个快速的应用。")}
        </p>
      </div>
      <nav className="footer-links" aria-label={localize(lang, en ? "Site" : "站点")}>
        {columns.filter((column) => column.links.length).map((column) => (
          <div key={column.title}>
            <h2>{column.title}</h2>
            {column.links.map(([href, label]) => (
              <SiteLink lang={lang} key={label} href={href}>
                {label}
              </SiteLink>
            ))}
          </div>
        ))}
      </nav>
      {sponsors.length ? (
        <div className="footer-sponsors" id="sponsors-footer">
          <span>{localize(lang, en ? "Sponsors" : "赞助商")}</span>
          <ul>
            {sponsors.map((s) => {
              const name = sponsorName(s, lang);
              const say = sponsorTagline(s, lang);
              return (
                <li key={s.id}>
                  <a
                    href={s.url}
                    target="_blank"
                    rel="sponsored noopener"
                    title={`${name} — ${say}`}
                    aria-label={`${localize(lang, en ? "Sponsors" : "赞助商")}: ${name}`}
                  >
                    <span
                      className="sponsor-logo sponsor-logo-light"
                      aria-hidden="true"
                      dangerouslySetInnerHTML={{ __html: scopeSvgIds(s.light, `foot-l-${s.id}`) }}
                    />
                    <span
                      className="sponsor-logo sponsor-logo-dark"
                      aria-hidden="true"
                      dangerouslySetInnerHTML={{ __html: scopeSvgIds(s.dark, `foot-d-${s.id}`) }}
                    />
                  </a>
                </li>
              );
            })}
          </ul>
          {contactHref ? (
            <a className="footer-sponsors-cta" href={contactHref}>
              {localize(lang, en ? "Become a sponsor" : "成为赞助商")} →
            </a>
          ) : null}
        </div>
      ) : null}
      {/* The product's name and the year the page was built; Contact on the right. */}
      <p className="footer-fine">
        <span>
          © {new Date().getFullYear()} {brand.productName}
        </span>
        {contactHref ? <a href={contactHref}>{t.contact}</a> : null}
      </p>
    </footer>
  );
}
