// The legal page's body: each product's license and source, what the products are
// based on, the data other services provide, trademarks and whom to ask.
import { brand, contactHref } from "@/lib/brand";
import { localize } from "@/lib/site-i18n";
import { localized, type Language } from "@/lib/site";
import { licensed, productPath } from "@/lib/products";
import { SiteLink } from "@/components/site/SiteLink";

const fill = (template: string, values: Record<string, string>) =>
  template.replace(/\{(\w+)\}/g, (all, key) => values[key] ?? all);

export function Legal({ lang }: { lang: Language }) {
  const en = lang !== "zh";
  const t = localize(lang, {
    licenses: en ? "Licenses" : "许可证",
    licensesLead: en
      ? "Each product has its own license. Products that are open source link their code; others say so."
      : "每个产品有自己的许可证。开源产品附有源代码链接，不开源的产品会注明。",
    product: en ? "Product" : "产品",
    license: en ? "License" : "许可证",
    source: en ? "Source code" : "源代码",
    unpublished: en ? "Not published yet" : "尚未公开",
    closed: en ? "Closed source" : "不开源",
    basedTitle: en ? "Based on other projects" : "基于其他项目",
    based: en ? "{name} is based on {base}, licensed under {license}." : "{name} 基于 {base}，许可证为 {license}。",
    basedBy: en ? "{name} is based on {base} by {author}, licensed under {license}." : "{name} 基于 {author} 的 {base}，许可证为 {license}。",
    notAffiliated: en
      ? "{product} is not affiliated with or endorsed by the {upstream} project."
      : "{product} 与 {upstream} 项目没有关联，也未获其认可。",
    thirdTitle: en ? "Third-party software" : "第三方软件",
    third: en
      ? "Each product lists the open-source components it includes, with their licenses, on its About page and in the notices file that comes with it."
      : "每个产品在其“关于”页及随附的声明文件中列出所包含的开源组件及其许可证。",
    dataTitle: en ? "Data from other services" : "来自其他服务的数据",
    weather: en
      ? "The weather on the Welcome page comes from Open-Meteo, under CC BY 4.0."
      : "“欢迎”页的天气来自 Open-Meteo，采用 CC BY 4.0 许可。",
    makers: en
      ? "The makers of network hardware on the Devices page come from the IEEE registry of hardware addresses."
      : "“设备”页上网络硬件的制造商来自 IEEE 硬件地址登记表。",
    marksTitle: en ? "Trademarks" : "商标",
    marks: en
      ? "Names and logos of other companies and products belong to their owners. Showing them does not mean that they endorse {product}."
      : "其他公司与产品的名称和标志归其所有者所有。显示它们并不表示其认可 {product}。",
    contactTitle: en ? "Contact" : "联系",
    contact: en ? "For questions about licenses or these notices, write to {email}." : "有关许可证或这些声明的问题，请写信至 {email}。",
  });
  const list = licensed(lang);
  return (
    <div className="site-prose privacy-content legal-content">
      <h2>{t.licenses}</h2>
      <p>{t.licensesLead}</p>
      <table>
        <thead>
          <tr>
            <th>{t.product}</th>
            <th>{t.license}</th>
            <th>{t.source}</th>
          </tr>
        </thead>
        <tbody>
          {list.map((product) => (
            <tr key={product.id}>
              <td data-label={t.product}>
                <SiteLink lang={lang} href={product.page ?? localized(lang, productPath(product.id))}>
                  {product.name}
                </SiteLink>
              </td>
              <td data-label={t.license}>
                <a href={product.license.url}>{product.license.name}</a>
              </td>
              <td data-label={t.source}>
                {product.source === "unpublished" ? (
                  t.unpublished
                ) : product.source === "closed" ? (
                  t.closed
                ) : (
                  <a href={product.source.repository}>{product.source.repository.replace(/^https:\/\//, "")}</a>
                )}
              </td>
            </tr>
          ))}
        </tbody>
      </table>
      <h2>{t.basedTitle}</h2>
      <ul>
        {list
          .filter((product) => product.basedOn)
          .map((product) => {
            const base = product.basedOn!;
            const template = base.author ? t.basedBy : t.based;
            const [before, after] = fill(template, {
              name: product.name,
              author: base.author ?? "",
              license: base.license.name,
              base: "\u0000",
            }).split("\u0000");
            return (
              <li key={product.id}>
                {before}
                <a href={base.url}>{base.name}</a>
                {after}
              </li>
            );
          })}
      </ul>
      <p>{fill(t.notAffiliated, { upstream: brand.upstream.name })}</p>
      <h2>{t.thirdTitle}</h2>
      <p>{t.third}</p>
      <h2>{t.dataTitle}</h2>
      <ul>
        <li>{t.weather}</li>
        <li>{t.makers}</li>
      </ul>
      <h2>{t.marksTitle}</h2>
      <p>{t.marks}</p>
      {contactHref && brand.contactEmail ? (
        <>
          <h2>{t.contactTitle}</h2>
          <p>
            {(() => {
              const [before, after] = fill(t.contact, { email: "\u0000" }).split("\u0000");
              return (
                <>
                  {before}
                  <a href={contactHref}>{brand.contactEmail}</a>
                  {after}
                </>
              );
            })()}
          </p>
        </>
      ) : null}
    </div>
  );
}
