import { brand } from "@/lib/brand";
import { copyFor, localize } from "@/lib/site-i18n";
import { SiteFrame } from "@/components/site/SiteFrame";
import { pageMetadata } from "@/lib/page";
import { localized, policies, repo, site, text, type Language, type Policy as PolicyName } from "@/lib/site";
import { SiteLink } from "@/components/site/SiteLink";
import { BadgeCheck, FileText, Landmark, ShieldAlert, ShieldCheck, type LucideIcon } from "lucide-react";
import { Legal } from "./Legal";

const icons: Record<PolicyName, LucideIcon> = {
  privacy: ShieldCheck,
  terms: FileText,
  legal: Landmark,
  signing: BadgeCheck,
  security: ShieldAlert,
};

const summary = (lang: Language, policy: PolicyName) => {
  const en = lang !== "zh";
  return {
    privacy: localize(lang, en
      ? "How {product} stores data and connects to update services."
      : "{product} 的本地数据存储、更新请求与网络连接。"),
    terms: localize(lang, en
      ? "The rules for using {product}'s apps and this website."
      : "使用 {product} 各应用与本网站的规则。"),
    legal: localize(lang, en
      ? "Each product's license, the projects they are based on, and trademarks."
      : "各产品的许可证、所基于的项目与商标。"),
    signing: localize(lang, en ? "The project's public code signing policy." : "{product} 项目的公开代码签名策略。"),
    security: localize(lang, en
      ? "Report a vulnerability privately to the {product} maintainers."
      : "向 {product} 维护者私下报告安全漏洞。"),
  }[policy];
};

export const policyMetadata = (lang: Language, policy: PolicyName) =>
  pageMetadata({
    lang,
    path: "/" + policy + "/",
    title: text[lang][policy] + ` · ${brand.productName}`,
    description: summary(lang, policy),
  });

export function Policy({ lang, policy }: { lang: Language; policy: PolicyName }) {
  const en = lang !== "zh",
    title = text[lang][policy];
  return (
    <SiteFrame lang={lang} path={"/" + policy + "/"} title={title}>
      <div className="site-wrap">
        <header className="page-head policy-head">
          <h1 data-rise="">{title}</h1>
          <p data-rise="2">{summary(lang, policy)}</p>
        </header>
        <div className="policy-body">
        <nav className="policy-nav" aria-label={localize(lang, en ? "Policies" : "政策")} data-rise="2">
          {policies.map((name) => {
            const Icon = icons[name];
            return (
              <SiteLink
                key={name}
                lang={lang}
                href={localized(lang, "/" + name + "/")}
                aria-current={name === policy ? "page" : undefined}
              >
                <Icon aria-hidden="true" size={17} strokeWidth={1.75} />
                <span>{text[lang][name]}</span>
              </SiteLink>
            );
          })}
        </nav>
        <article className="panel policy-panel" data-rise="3">
          {policy === "terms" && lang !== "en" && (
            <p className="policy-note">
              {localize(lang, en ? "These terms are in English, the version that applies." : "本条款以英文为准。")}
            </p>
          )}
          {policy === "legal" ? (
            <Legal lang={lang} />
          ) : policy === "security" ? (
            <div className="site-prose">
              <p>
                {localize(lang, en
                  ? "Send the affected {product} and Windows versions, reproduction steps and expected impact to the maintainers."
                  : "请提供受影响的 {product} 与 Windows 版本、复现步骤和可能的影响。")}
              </p>
              <ul>
                {repo && (
                  <li>
                    <a href={repo + "/security/advisories/new"}>
                      {localize(lang, en ? "GitHub private vulnerability report" : "GitHub 私密漏洞报告")}
                    </a>
                  </li>
                )}
                {site.contact && brand.contactEmail && (
                  <li>
                    <a href={`mailto:${brand.contactEmail}`}>{brand.contactEmail}</a>
                  </li>
                )}
              </ul>
            </div>
          ) : (
            <div
              className={"site-prose" + (policy === "privacy" ? " privacy-content" : policy === "terms" ? " legal-content" : "")}
              dangerouslySetInnerHTML={{ __html: site.translations[lang][policy] }}
            />
          )}
        </article>
        </div>
      </div>
    </SiteFrame>
  );
}
