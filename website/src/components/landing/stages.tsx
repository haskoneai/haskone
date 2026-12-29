import { Icon } from "@/components/site/Icon";
import { brand } from "@/lib/brand";
import type { LandingWords } from "@/lib/landing";

type Words = { words: LandingWords["stage"] };

// The small pictures in the feature cards. Decoration: the card's text says it all.

const sites = [
  ["contoso-shop", "Laravel", true],
  ["northwind", "WordPress", true],
  ["wingtip-ui", "Vite", false],
] as const;

export function SitesStage() {
  return (
    <ul className="ld-sites">
      {sites.map(([name, kind, running]) => (
        <li key={name}>
          <i data-on={running || undefined} />
          <span className="ld-mono">{name}.test</span>
          <em>{kind}</em>
        </li>
      ))}
    </ul>
  );
}

export function AiStage({ words }: Words) {
  return (
    <div className="ld-route">
      <span className="ld-chip">Claude Code</span>
      <span className="ld-wire" />
      <span className="ld-chip is-main">
        <img src="/assets/brand.svg" width="18" height="18" alt="" />
        {brand.productName} AI
      </span>
      <span className="ld-wire" />
      <span className="ld-route-ends">
        <span className="ld-chip is-busy">{words.busy}</span>
        <span className="ld-chip is-live">{words.answers}</span>
      </span>
    </div>
  );
}

const loads = [38, 52, 44, 63, 49, 74, 58, 86, 61, 47, 55, 41];
export function MonitorStage({ words }: Words) {
  return (
    <div className="ld-monitor">
      <div className="ld-bars">
        {loads.map((load, i) => (
          <span key={i} style={{ height: `${load}%`, animationDelay: `${i * 90}ms` }} />
        ))}
      </div>
      <dl>
        {[
          ["CPU", "24%"],
          [words.memory, "11.2 GB"],
          ["GPU", "9%"],
        ].map(([name, value]) => (
          <div key={name}>
            <dt>{name}</dt>
            <dd>{value}</dd>
          </div>
        ))}
      </dl>
    </div>
  );
}

export function StudioStage({ words }: Words) {
  const editors = [`${brand.productName} Studio`, "VS Code", "Cursor", "PhpStorm"];
  return (
    <div className="ld-open">
      <span className="ld-chip is-main">
        {words.open}
        <Icon name="chevron" size={14} />
      </span>
      <ul>
        {editors.map((editor, i) => (
          <li key={editor}>
            {editor}
            {i === 0 && <Icon name="check" size={14} />}
          </li>
        ))}
      </ul>
    </div>
  );
}
