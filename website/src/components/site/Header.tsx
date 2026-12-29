import { ViewTransition } from "react";
import { brand, brandLogo } from "@/lib/brand";
import { docsBaseFor, localized, site, text, type Language } from "@/lib/site";
import { DownloadButton } from "./DownloadButton";
import { LanguageSwitch } from "./LanguageSwitch";
import { localize } from "@/lib/site-i18n";
import { MastFrame, MastMenu, SearchButton, ThemeButton } from "./HeaderTools";
import { Icon } from "./Icon";
import { SiteLink } from "./SiteLink";


interface Props {
  lang: Language;
  path: string;
  alternate?: boolean;
  wide?: boolean;
}

export function Header({ lang, path, alternate = true, wide = false }: Props) {
  const t = text[lang],
    en = lang !== "zh";
  const links = [
    { href: localized(lang, "/products/"), label: t.products, current: path.startsWith("/products/") },
    { href: docsBaseFor(lang), label: t.docs, current: path.startsWith("/docs/") || path.startsWith("/zh/docs/") },
    { href: localized(lang, "/download/"), label: t.download, current: path === "/download/" },
    { href: localized(lang, "/#faq"), label: t.questions, current: false },
  ];
  const menu = localize(lang, en ? "Menu" : "菜单");
  return (
    <MastFrame wide={wide}>
      <div className="mast-inner">
        <SiteLink lang={lang} className="brand" href={localized(lang)}>
          <img src={brandLogo} width="22" height="22" alt="" />
          {brand.productName}
        </SiteLink>
        <nav className="mast-nav" aria-label={localize(lang, en ? "Main" : "主导航")}>
          {links.map((link) => (
            <SiteLink
              lang={lang}
              key={link.href}
              href={link.href}
              aria-current={link.current ? "page" : undefined}
            >
              {link.label}
              {link.current && (
                // Moving between pages, the mark slides from one link to the next.
                <ViewTransition name="mast-current" share="mast-current" default="none">
                  <i className="mast-current" aria-hidden="true" />
                </ViewTransition>
              )}
            </SiteLink>
          ))}
        </nav>
        <div className="mast-tools">
          <SearchButton label={t.search}>
            <Icon name="search" size={16} />
            <span className="label">{t.search}</span>
            <kbd>Ctrl K</kbd>
          </SearchButton>
          <ThemeButton label={t.theme} options={t.themeOptions} />
          {alternate && (
            <>
              <LanguageSwitch lang={lang} path={path} label={t.language} />
              {/* Fetch the destination on intent; its scripts start only on navigation. */}
              <script
                type="speculationrules"
                dangerouslySetInnerHTML={{
                  __html: JSON.stringify({ prefetch: [{ source: "document", where: { selector_matches: ".language-option:not([aria-checked=true]), .language-offer-go" }, eagerness: "moderate" }] }),
                }}
              />
            </>
          )}
          <DownloadButton
            primary
            quiet
            className="is-small mast-get"
            href={site.release.files.installer?.url}
            arm64={site.release.files.installerArm64?.url}
            page={localized(lang, "/download/")}
            started={t.started}
          >
            {t.download}
          </DownloadButton>
          <MastMenu label={menu}>
            <SearchButton label={t.search}><Icon name="search" size={16} />{t.search}</SearchButton>
            {links.map((link) => (
              <SiteLink lang={lang} key={link.href} href={link.href}>
                {link.label}
              </SiteLink>
            ))}
          </MastMenu>
        </div>
      </div>
    </MastFrame>
  );
}
