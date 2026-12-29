// The engine (the local web stack and AI code) stays free of the task
// manager's argus-* crates, so it can be built and licensed on its own
// (docs/development/engine.md). Fails when an engine crate declares an
// argus-* dependency or names one in its source.
import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync, readdirSync } from "node:fs";
import { join, resolve } from "node:path";

const root = resolve(import.meta.dirname, "../..");
export const ENGINE = ["haskone-brand", "haskone-cli", "haskone-core", "haskone-platform"];

function sources(folder) {
  return readdirSync(folder, { withFileTypes: true, recursive: true })
    .filter((entry) => entry.isFile() && /\.(rs|js|html|css)$/.test(entry.name))
    .map((entry) => join(entry.parentPath, entry.name));
}

test("engine crates declare no argus-* dependency", () => {
  for (const crate of ENGINE) {
    const manifest = readFileSync(join(root, "crates", crate, "Cargo.toml"), "utf8");
    const declared = manifest
      .split("\n")
      .filter((line) => !line.trim().startsWith("#"))
      .filter((line) => /^\s*argus[-_][\w-]*\s*=/.test(line) || /path\s*=\s*"[^"]*argus-/.test(line));
    assert.deepEqual(declared, [], `${crate}/Cargo.toml depends on the task manager`);
  }
});

test("engine sources use no argus-* crate", () => {
  for (const crate of ENGINE) {
    for (const file of sources(join(root, "crates", crate))) {
      if (file.includes(`${join("crates", crate, "target")}`)) continue;
      const uses = readFileSync(file, "utf8")
        .split("\n")
        .map((line, i) => [i + 1, line])
        .filter(([, line]) => !/^\s*(\/\/|\*|#)/.test(line))
        .filter(([, line]) => /\bargus_(core|app|service|view_logic|update_signature)\b/.test(line));
      assert.deepEqual(uses, [], `${file} uses the task manager's code`);
    }
  }
});
