import assert from "node:assert/strict";
import { test } from "node:test";
import { services, workerConfig } from "../../website/scripts/workers.mjs";

test("each service is named after the brand and routed on its domain", () => {
  const brand = { executable: "contoso", homepage: "https://contoso.example/" };
  const configs = services.map((service) => workerConfig(service, brand));
  assert.deepEqual(configs.map((c) => c.name), ["contoso-downloads", "contoso-updates", "contoso-website", "contoso-www"]);
  assert.deepEqual(
    configs.map((c) => c.routes[0].pattern),
    ["dl.contoso.example", "update.contoso.example", "contoso.example", "www.contoso.example"],
  );
  assert.equal(configs[2].assets.not_found_handling, "404-page");
});

test("a brand without a homepage is not deployed", () => {
  assert.throws(() => workerConfig("site", { executable: "contoso", homepage: "" }), /homepage/);
});
