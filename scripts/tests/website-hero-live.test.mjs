import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import test from "node:test";
import { curvePath, EDGE, firstDemo, POINTS, programs, servers, step, total } from "../../website/src/components/landing/live-data.ts";

const ticks = (demo, count) => Array.from({ length: count }).reduce((now) => step(now, { type: "tick" }), demo);

test("the published home page shows the pictures or the live demo", () => {
  const { hero } = JSON.parse(readFileSync(new URL("../../website/public-settings.json", import.meta.url), "utf8"));
  assert.ok(["screenshots", "live"].includes(hero));
});

test("the first readings are the same every time, so the server and the browser draw one picture", () => {
  assert.deepEqual(firstDemo(), firstDemo());
  const demo = firstDemo();
  assert.equal(demo.power, "on");
  for (const [key, values] of Object.entries(demo.series)) {
    assert.equal(values.length, POINTS, key);
    assert.ok(values.every((value) => Number.isFinite(value) && value >= 0), key);
  }
  assert.ok(demo.series.cpu.every((value) => value <= 100));
});

test("each second moves every curve one reading along", () => {
  const demo = firstDemo(),
    next = ticks(demo, 1);
  assert.deepEqual(next.series.cpu.slice(0, -1), demo.series.cpu.slice(1));
  assert.equal(next.uptime, demo.uptime + 1);
});

test("Stop ends the web server first and the database last, and Start brings them back", () => {
  let demo = step(firstDemo(), { type: "power" });
  assert.equal(demo.power, "stopping");
  // Pressed again while it works, the button does nothing.
  assert.equal(step(demo, { type: "power" }), demo);
  const running = (now) => servers.filter((_, i) => now.up[i]).map((server) => server.id);
  assert.deepEqual(running(ticks(demo, 1)), ["php", "mariadb"]);
  assert.deepEqual(running(ticks(demo, 2)), ["mariadb"]);
  demo = ticks(demo, 3);
  assert.equal(demo.power, "off");
  demo = ticks(demo, POINTS);
  assert.equal(total(demo, servers.map((server) => "s:" + server.id))[EDGE], 0);
  assert.equal(demo.uptime, 0);
  demo = step(demo, { type: "power" });
  assert.deepEqual(running(ticks(demo, 1)), ["mariadb"]);
  demo = ticks(demo, 3);
  assert.equal(demo.power, "on");
  assert.equal(demo.uptime, 3);
});

test("pausing all AI stops the router and leaves the user's own programs running", () => {
  const demo = ticks(step(firstDemo(), { type: "pause" }), POINTS);
  for (const { id } of programs) assert.equal(demo.series["am:" + id][EDGE] > 0, id !== "router", id);
  const later = ticks(demo, 30);
  assert.equal(later.aiRequests, demo.aiRequests);
});

test("a curve runs through its readings and stays inside the drawing", () => {
  const path = curvePath([0, 5, 10, 20], 10, 100);
  assert.ok(path.startsWith("M0 100C"));
  assert.ok(path.endsWith(" 3 0"));
  assert.equal(path.split("C").length, 4);
  assert.ok(!/NaN|-/.test(path));
});
