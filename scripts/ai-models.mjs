// Brings haskone AI's own list of models up to date from the public lists of
// the providers that publish one. Usage: node scripts/ai-models.mjs [--check]
import { readFileSync, writeFileSync } from "node:fs";
import { t } from "./lib/console-language.mjs";
import { OPEN_LISTS, refreshed } from "../crates/haskone-core/src/freellmapi/models.mjs";

const file = new URL("../crates/haskone-core/src/freellmapi/models.json", import.meta.url);
const before = JSON.parse(readFileSync(file, "utf8"));
const after = await refreshed(before, Object.keys(OPEN_LISTS), fetch);

const ids = (list) => new Set(list.models.map((model) => `${model.platform}: ${model.modelId}`));
const [old, now] = [ids(before), ids(after)];
const gone = [...old].filter((id) => !now.has(id));
const added = [...now].filter((id) => !old.has(id));
for (const id of gone) console.log(`- ${id}`);
for (const id of added) console.log(`+ ${id}`);
console.log(t(`${after.models.length} 个模型，移除 ${gone.length} 个，新增 ${added.length} 个`,
  `${after.models.length} models, ${gone.length} gone, ${added.length} new`));

if (!process.argv.includes("--check") && gone.length + added.length > 0) {
  // One model a line, so that a change shows in the diff as that model.
  const rows = (list) => `[\n${list.map((row) => `  ${JSON.stringify(row)}`).join(",\n")}\n ]`;
  const today = new Date().toISOString().slice(0, 10).replaceAll("-", ".");
  const version = today > before.version ? today : before.version;
  const parts = Object.entries({ ...after, version }).map(([key, value]) =>
    ` ${JSON.stringify(key)}: ${Array.isArray(value) && value.length ? rows(value) : JSON.stringify(value)}`);
  writeFileSync(file, `{\n${parts.join(",\n")}\n}\n`);
}
