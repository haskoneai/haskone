import { brand, brandLogo } from "@/lib/brand";
import { localize } from "@/lib/site-i18n";
import { pageMetadata } from "@/lib/page";
import { localized, text, type Language } from "@/lib/site";
import { changelogPath, productOf, productPath, products, type Product, type ProductId } from "@/lib/products";
import { changelogTitle } from "@/views/Changelog";
import { SiteFrame } from "@/components/site/SiteFrame";
import { SiteLink } from "@/components/site/SiteLink";
import { Icon } from "@/components/site/Icon";
import { Avatar } from "@/components/landing/Avatar";
import { StudioMark } from "@/components/landing/StudioMark";

const words = (lang: Language) => {
  const en = lang !== "zh";
  return localize(lang, {
    title: en ? "Products" : "产品",
    lead: en
      ? "Apps for your PC, your local server and your AI tools. Each has its own license; not every one is open source."
      : "用于电脑、本地服务器与 AI 工具的应用。每个产品有自己的许可证，并非都是开源的。",
    available: en ? "Available" : "可用",
    soon: en ? "Coming soon" : "即将推出",
    included: en ? "In {product} now" : "现已包含在 {product} 中",
    license: en ? "License" : "许可证",
    source: en ? "Source code" : "源代码",
    unpublished: en ? "Not published yet" : "尚未公开",
    closed: en ? "Closed source" : "不开源",
    status: en ? "Status" : "状态",
    platform: en ? "Platform" : "平台",
    learn: en ? "Learn more" : "了解更多",
    get: en ? "Get {product}" : "获取 {product}",
    all: en ? "All products" : "全部产品",
    legal: en ? "Licenses and notices" : "许可证与声明",
  });
};

const fill = (template: string, values: Record<string, string>) =>
  template.replace(/\{(\w+)\}/g, (all, key) => values[key] ?? all);

function Mark({ product, size, big = false }: { product: Product; size: number; big?: boolean }) {
  if (product.face)
    return (
      <span className="prod-face" style={{ width: size, height: size }}>
        <Avatar schedule={big ? "statement" : "headline"} />
      </span>
    );
  if (product.id === "studio")
    return (
      <span className="prod-face" style={{ width: size, height: size }}>
        <StudioMark />
      </span>
    );
  return product.id === "haskone" ? (
    <img className="prod-logo" src={brandLogo} width={size} height={size} alt="" />
  ) : (
    <span className="prod-glyph" style={{ width: size, height: size }} aria-hidden="true">
      <Icon name={product.icon} size={Math.round(size * 0.5)} />
    </span>
  );
}

function statusOf(lang: Language, product: Product) {
  const t = words(lang);
  return { available: t.available, soon: t.soon, included: t.included }[product.availability];
}

function SourceFact({ lang, product }: { lang: Language; product: Product }) {
  const t = words(lang);
  if (product.source === "unpublished") return <>{t.unpublished}</>;
  if (product.source === "closed") return <>{t.closed}</>;
  return <a href={product.source.repository}>{product.source.repository.replace(/^https:\/\//, "")}</a>;
}

export const productsMetadata = (lang: Language) =>
  pageMetadata({
    lang,
    path: "/products/",
    title: words(lang).title + ` · ${brand.productName}`,
    description: words(lang).lead,
  });

export function ProductIndex({ lang }: { lang: Language }) {
  const t = words(lang);
  return (
    <SiteFrame lang={lang} path="/products/" title={t.title}>
      <div className="site-wrap">
        <header className="page-head">
          <h1 data-rise="">{t.title}</h1>
          <p data-rise="2">{t.lead}</p>
        </header>
        <ul className="prod-grid" data-rise="3">
          {products(lang).map((product) => (
            <li key={product.id}>
              <SiteLink lang={lang} className="prod-card panel" href={localized(lang, productPath(product.id))}>
                <span className="prod-card-head">
                  <Mark product={product} size={40} />
                  <span className={"prod-status is-" + product.availability}>{statusOf(lang, product)}</span>
                </span>
                <span className="prod-name">{product.name}</span>
                <span className="prod-tagline">{product.tagline}</span>
              </SiteLink>
            </li>
          ))}
        </ul>
        <p className="prod-legal-link">
          <SiteLink lang={lang} className="text-link" href={localized(lang, "/legal/")}>
            {t.legal} →
          </SiteLink>
        </p>
      </div>
    </SiteFrame>
  );
}

export const productMetadata = (lang: Language, id: ProductId) => {
  const product = productOf(lang, id);
  return pageMetadata({
    lang,
    path: productPath(id),
    title: product.name + ` · ${brand.productName}`,
    description: product.tagline,
  });
};

export function ProductPage({ lang, id }: { lang: Language; id: ProductId }) {
  const t = words(lang),
    product = productOf(lang, id),
    partOf = product.partOf && productOf(lang, product.partOf);
  const facts: [string, React.ReactNode][] = [
    [t.status, statusOf(lang, product)],
    [t.platform, "Windows"],
    [
      t.license,
      <a key="license" href={product.license.url}>
        {product.license.name}
      </a>,
    ],
    [t.source, <SourceFact key="source" lang={lang} product={product} />],
    [
      text[lang].changelog,
      <SiteLink key="changelog" lang={lang} href={localized(lang, changelogPath(id))}>
        {changelogTitle(lang, id)}
      </SiteLink>,
    ],
  ];
  return (
    <SiteFrame lang={lang} path={productPath(id)} title={product.name}>
      <div className="site-wrap">
        <header className="page-head prod-head">
          <div data-rise="">
            <Mark product={product} size={64} big />
          </div>
          <h1 data-rise="">{product.name}</h1>
          <p data-rise="2">{product.tagline}</p>
          <div className="prod-actions" data-rise="2">
            {product.id === "haskone" ? (
              <>
                <SiteLink lang={lang} className="btn is-primary" href={localized(lang, "/download/")}>
                  <Icon name="download" size={16} /> {text[lang].download}
                </SiteLink>
                <SiteLink lang={lang} className="btn" href={localized(lang)}>
                  {t.learn}
                </SiteLink>
              </>
            ) : partOf ? (
              <SiteLink lang={lang} className="btn is-primary" href={localized(lang, productPath(partOf.id))}>
                {fill(t.get, { product: partOf.name })}
              </SiteLink>
            ) : null}
          </div>
        </header>
        <div className="prod-body" data-rise="3">
          <article className="panel site-prose">
            <p>{product.summary}</p>
            <ul>
              {product.points.map((point) => (
                <li key={point}>{point}</li>
              ))}
            </ul>
          </article>
          <aside className="panel prod-facts">
            <dl>
              {facts.map(([name, value]) => (
                <div key={name}>
                  <dt>{name}</dt>
                  <dd>{value}</dd>
                </div>
              ))}
            </dl>
            <SiteLink lang={lang} className="text-link" href={localized(lang, "/products/")}>
              ← {t.all}
            </SiteLink>
          </aside>
        </div>
      </div>
    </SiteFrame>
  );
}
