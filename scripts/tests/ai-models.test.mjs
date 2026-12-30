import assert from "node:assert/strict";
import { createPublicKey, verify } from "node:crypto";
import test from "node:test";
import { SOURCE, install, updated } from "../../crates/haskone-core/src/freellmapi/models.mjs";

const row = (modelId, platform = "kilo") => ({ platform, modelId, intelligenceRank: 3, speedRank: 4 });
const free = (id) => ({ id, name: `Maker: ${id}`, pricing: { prompt: "0", completion: "0" } });

function router(answer) {
  const asked = [];
  const target = {
    fetch: async (url, init) => {
      asked.push({ url: String(url), init });
      return answer(String(url));
    },
  };
  const env = {};
  const list = { version: "2026.01.01", models: [row("old:free"), row("other", "google")] };
  install({ list, agent: "haskone:1:hask.one", platforms: () => ["kilo", "google"], target, env });
  return { asked, env, target };
}

test("the list is answered in the process, signed, and asks only providers in use", async () => {
  const models = Array.from({ length: 12 }, (_, at) => free(`new-${at}:free`));
  const { asked, env, target } = router(() => Response.json({ data: models }));
  const answer = await target.fetch(`${SOURCE}/v1/latest`);
  const body = Buffer.from(await answer.arrayBuffer());
  const signature = Buffer.from(answer.headers.get("x-catalog-signature"), "base64");
  assert.ok(verify(null, body, createPublicKey(env.CATALOG_PUBKEY), signature));
  const list = JSON.parse(body);
  assert.equal(list.models.length, 13);
  assert.ok(!list.models.some((model) => model.modelId === "old:free"));
  assert.deepEqual(asked.map((one) => new URL(one.url).hostname), ["api.kilo.ai"]);
  const again = await target.fetch(`${SOURCE}/v1/latest?since=${list.version}`);
  assert.equal(again.status, 304);
});

test("the router's maker is never asked, and is not named to others", async () => {
  const { asked, target } = router(() => new Response("{}"));
  for (const host of ["freellmapi.co", "api.freellmapi.co", "wrapped.freellmapi.co"])
    await assert.rejects(target.fetch(`https://${host}/v1/latest`));
  assert.equal(asked.length, 0);
  await target.fetch("https://example.com/", { headers: { "Client-Agent": "FreeLLMAPI:1:x" } });
  assert.equal(asked[0].init.headers["Client-Agent"], "haskone:1:hask.one");
});

test("a short or failed answer takes nothing away", async () => {
  const list = { models: [row("a:free")] };
  assert.equal(updated(list, "kilo", [free("b:free")]), list);
  const { target } = router(() => { throw new Error("offline"); });
  const answer = await (await target.fetch(`${SOURCE}/v1/latest`)).json();
  assert.equal(answer.models.length, 2);
});
