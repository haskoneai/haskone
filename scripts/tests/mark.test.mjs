import assert from "node:assert/strict";
import { test } from "node:test";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { DOTS, SIZES, master, vector } from "../lib/mark.mjs";

const brand = join(import.meta.dirname, "..", "..", "brands", "haskone");

test("the hundred dots are ten rows of ten", () => {
  assert.equal(DOTS.length, 10);
  for (const row of DOTS) assert.match(row, /^[#.]{10}$/);
});

test("the brand folder holds what the script draws", () => {
  assert.equal(readFileSync(join(brand, "logo.svg"), "utf8"), vector());
  assert.equal(readFileSync(join(brand, "dots.txt"), "utf8"), DOTS.join("\n") + "\n");
  for (const size of SIZES) {
    assert.equal(readFileSync(join(brand, "icons", `logo-${size}.svg`), "utf8"), master(size), `${size} px`);
  }
});
