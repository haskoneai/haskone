import { brand, branded } from "@/lib/brand";
import { landing } from "@/lib/landing";
import { about, developmentEn, localized, mebibytes, origin, released, repo, site, stable, stableEn } from "@/lib/site";

export const dynamic = "force-static";

const t = landing.en;
const words = (value: string) => branded(value).replaceAll("{upstream}", brand.upstream.name);
const markdown = (path: string) => origin + "/llms.mdx" + path + "content.md";

// The site for language models (llmstxt.org): what the product is, the facts the home
// page states, and the stable documentation as Markdown.
export function GET() {
  const r = site.release,
    { installer, portable, installerArm64, portableArm64 } = r.files;
  const published = site.changelog.en[0]?.version === r.version ? site.changelog.en[0].date : r.published.slice(0, 10);
  const arm64Lines = installerArm64 && portableArm64
    ? [
        `- Installer (ARM64): ${installerArm64.url} (${mebibytes(installerArm64.size)} MiB, SHA-256 ${installerArm64.sha256})`,
        `- Portable edition (ARM64): ${portableArm64.url} (${mebibytes(portableArm64.size)} MiB, SHA-256 ${portableArm64.sha256})`,
      ]
    : [];
  const lines = [
    "# " + brand.productName,
    "",
    "> " + about.en.description,
    "",
    about.en.lead,
    "",
    "中文简介：" + about.zh.description,
    "",
    installer ? `- Latest release: ${r.tag}, released ${published}` : "- Latest release: none yet (in development)",
    "- System requirements: " + site.translations.en.operatingSystem,
    "- Price and license: free and open source under AGPL-3.0",
    ...(installer && portable
      ? [
          `- Installer: ${installer.url} (${mebibytes(installer.size)} MiB, SHA-256 ${installer.sha256})`,
          `- Portable edition: ${portable.url} (${mebibytes(portable.size)} MiB, SHA-256 ${portable.sha256})`,
        ]
      : []),
    ...arm64Lines,
    "- Source code: " + (repo || "not published yet"),
    "",
    "Features:",
    "",
    ...Object.values(t.features.items).map(([title, body]) => `- ${words(title)}: ${words(body)}`),
    ...t.uses.items.map(([title, body]) => `- ${words(title)}: ${words(body)}`),
    "",
    "Questions:",
    "",
    ...t.faqs.map(([, question, answer]) => `- ${words(question)} ${words(answer)}`),
    "",
    `Official documentation is available in English and Chinese. The sections after Website link to the Markdown of each page in the English stable edition${released ? `, released with ${r.tag}` : ""}.`,
    "",
    "## Website",
    "",
    `- [Home](${origin}/): overview in English; the Chinese home page is ${origin}/zh/`,
    `- [Download](${origin}/download/): installer, portable edition, system requirements and checksums`,
    `- [Changelog](${origin}/changelog/): new features, fixes and upgrade notes in every release`,
    `- [Privacy](${origin}/privacy/): local data, update requests and network connections`,
    `- [Security](${origin}/security/): reporting a vulnerability`,
    "",
    ...stableEn.nav.flatMap((group) => [
      "## " + group.label,
      "",
      ...group.items.flatMap((item) => [
        `- [${item.label}](${markdown(item.path)})` + (item.note ? ": " + item.note : ""),
        ...(item.children ?? []).map(
          (child) => `  - [${child.label}](${markdown(child.path)})` + (child.note ? ": " + child.note : ""),
        ),
      ]),
      "",
    ]),
    "## Optional",
    "",
    `- [Full documentation](${origin}/llms-full.txt): every English page above in one file`,
    `- [Development documentation](${origin + developmentEn.base}): the main branch, with changes not yet released`,
    `- [Chinese documentation](${origin + stable.base}): the Simplified Chinese source documentation`,
    `- [Interaction latency](${origin}/benchmarks/windows-interaction.json): raw timings of Argus and Task Manager, measured before this fork`,
    `- [简体中文首页](${origin + localized("zh")}): the home page in Chinese`,
  ];
  return new Response(lines.join("\n") + "\n", { headers: { "Content-Type": "text/plain; charset=utf-8" } });
}
