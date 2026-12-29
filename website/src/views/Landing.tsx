import type { StaticImageData } from "next/image";
import type { ReactNode } from "react";
import "@/styles/landing-route.css";
import { Avatar } from "@/components/landing/Avatar";
import { HeroTabs, type HeroShot } from "@/components/landing/HeroTabs";
import { AiStage, MonitorStage, SitesStage, StudioStage } from "@/components/landing/stages";
import { DownloadButton } from "@/components/site/DownloadButton";
import { Icon } from "@/components/site/Icon";
import { SiteFrame } from "@/components/site/SiteFrame";
import { SiteLink } from "@/components/site/SiteLink";
import { brand, branded, brandLogo } from "@/lib/brand";
import { landing, type LandingWords } from "@/lib/landing";
import { languageInfo } from "@/lib/languages";
import { localize } from "@/lib/site-i18n";
import { pageMetadata } from "@/lib/page";
import settings from "../../public-settings.json";
import { about, docsBaseFor, localized, organizationSchema, origin, released, site, softwareSchema, text, type Language } from "@/lib/site";
import intelligenceDark from "@/images/landing/intelligence-dark.webp";
import intelligenceLight from "@/images/landing/intelligence-light.webp";
import localhostDark from "@/images/landing/localhost-dark.webp";
import localhostLight from "@/images/landing/localhost-light.webp";
import modelsDark from "@/images/landing/models-dark.webp";
import modelsLight from "@/images/landing/models-light.webp";
import processesDark from "@/images/landing/processes-dark.webp";
import processesLight from "@/images/landing/processes-light.webp";
import projectsDark from "@/images/landing/projects-dark.webp";
import projectsLight from "@/images/landing/projects-light.webp";

// The upstream's name is brand data too, but no other page's text needs it as a placeholder.
const words = (value: string) => branded(value).replaceAll("{upstream}", brand.upstream.name);

// What the window under the headline shows: pictures of the app, or a working
// demo with made-up readings (docs/development/website.md).
const hero: string = settings.hero;
if (hero !== "screenshots" && hero !== "live") throw Error('website/public-settings.json: "hero" is "screenshots" or "live"');

// Pictures of the English app, in every language.
const pictures: Record<string, [StaticImageData, StaticImageData]> = {
  demo: [localhostLight, localhostDark],
  localhost: [localhostLight, localhostDark],
  intelligence: [intelligenceLight, intelligenceDark],
  projects: [projectsLight, projectsDark],
  models: [modelsLight, modelsDark],
  processes: [processesLight, processesDark],
};
const shotsFor = (t: LandingWords): HeroShot[] =>
  t.tabs.map(({ id, label, alt }) => {
    const [light, dark] = pictures[id];
    return { id, label, alt, light: light.src, dark: dark.src, width: light.width, height: light.height, live: id === "demo" };
  });
const stagesFor = (t: LandingWords): Record<keyof LandingWords["features"]["items"], ReactNode> => ({
  sites: <SitesStage />,
  ai: <AiStage words={t.stage} />,
  monitor: <MonitorStage words={t.stage} />,
  studio: <StudioStage words={t.stage} />,
});

export const landingMetadata = (lang: Language) =>
  pageMetadata({ lang, path: "/", title: about[lang].title, description: about[lang].description });

const schemaFor = (lang: Language, t: LandingWords) => [
  {
    "@context": "https://schema.org",
    "@type": "WebSite",
    "@id": origin + "/#website",
    name: brand.productName,
    url: origin + localized(lang),
    description: about[lang].description,
    about: { "@id": origin + "/#software" },
    publisher: { "@id": origin + "/#organization" },
    inLanguage: languageInfo(lang).tag,
  },
  organizationSchema,
  softwareSchema(lang, t.inside.groups.flatMap(({ items }) => items.map(words))),
  {
    "@context": "https://schema.org",
    "@type": "FAQPage",
    "@id": origin + localized(lang) + "#faq",
    mainEntity: t.faqs.map(([id, question, answer]) => ({
      "@type": "Question",
      "@id": `${origin}${localized(lang)}#${id}`,
      name: words(question),
      acceptedAnswer: { "@type": "Answer", text: words(answer) },
    })),
  },
];

function Actions({ lang, t }: { lang: Language; t: LandingWords }) {
  return (
    <div className="ld-actions">
      {released ? (
        <DownloadButton
          primary
          href={site.release.files.installer?.url}
          arm64={site.release.files.installerArm64?.url}
          page={localized(lang, "/download/")}
          started={text[lang].started}
        >
          {t.primary.released}
        </DownloadButton>
      ) : (
        <SiteLink lang={lang} className="btn is-primary" href={docsBaseFor(lang)}>
          {t.primary.soon}
        </SiteLink>
      )}
      <a className="btn" href="#features">
        {t.secondary}
      </a>
    </div>
  );
}

// Beside the platforms: a screen with the app's mark and a reading being drawn.
function PlatformsArt() {
  return (
    <div className="ld-art-screen" aria-hidden="true">
      <svg viewBox="0 0 240 180" width="100%" height="100%" focusable="false">
        <rect x="8" y="8" width="224" height="140" rx="14" className="ld-art-frame" />
        <rect x="18" y="18" width="204" height="120" rx="8" className="ld-art-glass" />
        <path d="M100 148L92 168H148L140 148" className="ld-art-frame" />
        <path d="M80 170H160" className="ld-art-stand" />
        <path d="M30 118L54 104L74 110L98 86L122 96L146 70L170 80L194 58L210 64V128H30Z" className="ld-art-area" />
        <path d="M30 118L54 104L74 110L98 86L122 96L146 70L170 80L194 58L210 64" pathLength={1} className="ld-art-line" />
      </svg>
      <img src={brandLogo} alt="" width={44} height={44} />
    </div>
  );
}

// Beside the questions: hask, and where the rest of the answers are.
function AskHask({ lang }: { lang: Language }) {
  const en = lang !== "zh";
  const t = localize(lang, {
    title: en ? "Still curious?" : "还有疑问？",
    body: en
      ? "{aiName} answers questions in the app, and the user guide covers every page."
      : "{aiName} 在应用中回答问题，用户指南介绍了每一个页面。",
    guide: en ? "Read the user guide" : "阅读用户指南",
  });
  return (
    <aside className="ld-ask">
      <span className="ld-ask-face" aria-hidden="true">
        <Avatar schedule="statement" />
      </span>
      <div className="ld-ask-bubble">
        <b>{t.title}</b>
        <p>{t.body}</p>
        <SiteLink lang={lang} className="text-link" href={docsBaseFor(lang)}>
          {t.guide} →
        </SiteLink>
      </div>
    </aside>
  );
}

export function Landing({ lang }: { lang: Language }) {
  const t = landing[lang];
  const stages = stagesFor(t);
  return (
    <SiteFrame lang={lang} path="/" title={about[lang].title} schema={schemaFor(lang, t)}>
      <div className="landing">
        <section className="ld-hero ld-narrow" aria-labelledby="hero-title">
          {released ? null : (
            <a className="ld-pill" href="#platforms">
              <b>{t.badge}</b>
              <span>{t.pill[0]}</span>
              <span className="ld-pill-more">{t.pill[1]}</span>
              <Icon name="arrow" size={14} />
            </a>
          )}
          <h1 id="hero-title">
            {t.headline[0]}{" "}
            <span className="ld-headline-face">
              <Avatar schedule="headline" intro />
            </span>{" "}
            {t.headline[1]}
          </h1>
          <p className="ld-lead">{words(t.lead)}</p>
          <Actions lang={lang} t={t} />
          <HeroTabs label={t.tabsLabel} name={brand.productName} logo={brandLogo} shots={shotsFor(t)} live={hero === "live"} wait={t.liveLoading} />
        </section>

        <section className="ld-wide" id="intelligence" aria-labelledby="statement-title">
          <div className="ld-statement">
            <div>
              <h2 id="statement-title">{t.statement.title}</h2>
              <p>{words(t.statement.body)}</p>
              <SiteLink lang={lang} className="text-link" href={docsBaseFor(lang) + "guide/ai/"}>
                {t.statement.link}
                <Icon name="arrow" size={14} />
              </SiteLink>
            </div>
            <span className="ld-statement-face" aria-hidden="true">
              <Avatar schedule="statement" intro />
            </span>
          </div>
        </section>

        <section className="ld-wide ld-section" id="features" aria-labelledby="features-title">
          <header className="ld-head">
            <h2 id="features-title">{t.features.title}</h2>
            <p>{words(t.features.lead)}</p>
          </header>
          <div className="ld-features">
            {(Object.keys(stages) as (keyof typeof stages)[]).map((id) => (
              <article className="ld-card" key={id}>
                <h3>{t.features.items[id][0]}</h3>
                <p>{words(t.features.items[id][1])}</p>
                <figure className="ld-figure" data-motion="" aria-hidden="true" data-markdown="skip">
                  {stages[id]}
                </figure>
              </article>
            ))}
          </div>
        </section>

        <section className="ld-wide ld-section" id="inside" aria-labelledby="inside-title">
          <header className="ld-head">
            <h2 id="inside-title">{t.inside.title}</h2>
          </header>
          <div className="ld-uses">
            {t.inside.groups.map(({ title, items }) => (
              <article className="ld-card" key={title}>
                <h3>{title}</h3>
                <ul className="ld-list">
                  {items.map((item) => (
                    <li key={item}>
                      <Icon name="check" size={16} />
                      <span>{words(item)}</span>
                    </li>
                  ))}
                </ul>
              </article>
            ))}
          </div>
        </section>

        <section className="ld-wide ld-section" id="uses" aria-labelledby="uses-title">
          <header className="ld-head">
            <h2 id="uses-title">{t.uses.title}</h2>
          </header>
          <div className="ld-uses">
            {t.uses.items.map(([title, body]) => (
              <article className="ld-card" key={title}>
                <h3>{words(title)}</h3>
                <p>{words(body)}</p>
              </article>
            ))}
          </div>
        </section>

        <section className="ld-narrow ld-section ld-split" id="platforms" aria-labelledby="platforms-title">
          <div>
            <h2 id="platforms-title">{words(t.download.title)}</h2>
            <p className="ld-lead">{t.download.lead}</p>
            <PlatformsArt />
          </div>
          <ul className="ld-platforms">
            {t.download.platforms.map(([name, note, state], i) => (
              <li key={name} data-now={i === 0 || undefined}>
                <span>
                  {i === 0 ? (
                    <SiteLink lang={lang} href={localized(lang, "/download/")}>
                      {name}
                    </SiteLink>
                  ) : (
                    <b>{name}</b>
                  )}
                  <small>{note}</small>
                </span>
                {i === 0 && (released ? <Icon name="download" size={18} /> : <em>{state}</em>)}
              </li>
            ))}
          </ul>
        </section>

        <section className="ld-narrow ld-section ld-split" id="faq" aria-labelledby="faq-title">
          <div className="ld-faq-side">
            <h2 id="faq-title">{t.faqTitle}</h2>
            <AskHask lang={lang} />
          </div>
          <div className="ld-faqs">
            {t.faqs.map(([id, question, answer], i) => (
              <details key={id} id={id} data-disclose="" open={i === 0}>
                <summary>
                  {words(question)}
                  <Icon name="plus" size={18} />
                </summary>
                <p>{words(answer)}</p>
              </details>
            ))}
          </div>
        </section>

        <section className="ld-narrow ld-closing" aria-labelledby="closing-title">
          <h2 id="closing-title">{t.closing.title}</h2>
          <p>{released ? t.closing.released : t.closing.body}</p>
          <Actions lang={lang} t={t} />
          <span className="ld-closing-face" aria-hidden="true">
            <Avatar schedule="closing" outline />
          </span>
        </section>
      </div>
    </SiteFrame>
  );
}
