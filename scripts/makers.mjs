// Builds crates/argus-core/src/makers.txt, the makers of network hardware
// by the first three bytes of a hardware address, which the Devices page
// shows. The source is Wireshark's `manuf` file, the IEEE registry with
// tidied names; it changes weekly, so refresh this now and then, not on
// every build.
//
//   node scripts/makers.mjs [path to a downloaded manuf file]

import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const SOURCE = "https://www.wireshark.org/download/automated/data/manuf";
const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const out = path.join(root, "crates/argus-core/src/makers.txt");

const text = process.argv[2]
  ? fs.readFileSync(process.argv[2], "utf8")
  : await (await fetch(SOURCE)).text();

// Legal forms and filler at the end of a name, removed until none is left.
const TAIL = /[\s,.]+(inc|incorporated|corp|corporation|co|company|ltd|limited|llc|l\.l\.c|gmbh|ag|sa|s\.a|s\.p\.a|spa|srl|bv|b\.v|nv|ab|as|a\/s|oy|oyj|kg|pty|plc|pte|kk|k\.k|sas|sl|s\.l|technology|technologies|electronics|communications)\.?$/i;

/** The name people know a maker by. */
export function tidy(name) {
  let shown = name.replace(/\s+/g, " ").trim();
  for (let before = ""; before !== shown; ) {
    before = shown;
    shown = shown.replace(TAIL, "").replace(/[\s,]+$/, "");
  }
  return shown || name.trim();
}

const rows = [];
for (const line of text.split(/\r?\n/)) {
  if (line.startsWith("#")) continue;
  const [prefix, short, full] = line.split("\t").map((part) => part?.trim());
  if (!/^[0-9A-F]{2}:[0-9A-F]{2}:[0-9A-F]{2}$/.test(prefix ?? "")) continue;
  const name = tidy(full || short || "");
  if (!name || /^private$/i.test(name)) continue;
  rows.push(`${prefix.replaceAll(":", "")}\t${name}`);
}
if (rows.length < 10000) throw new Error(`only ${rows.length} makers read; is the source right?`);
rows.sort();
fs.writeFileSync(out, rows.join("\n") + "\n");
console.log(`${rows.length} makers written to ${path.relative(root, out)}`);
