// haskone's own list of models for the AI router, given to it inside its own
// process. The launcher loads this before the server.
//
// The server was made to fetch a signed list from its maker's service. Here
// that request is answered from `models.json` beside this file, signed with
// a key made for this run, and every other request to that service fails: the
// router has no connection to it. The list is brought up to date from the
// open lists of the providers the user has set up, and of no one else.

import { createHash, generateKeyPairSync, sign } from "node:crypto";

/** The address the server asks for its list; nothing listens there. */
export const SOURCE = "http://models.invalid";
const BLOCKED = /(^|\.)freellmapi\.co$/i;

/** Providers that publish their models without a key. `free`: whether an
 * entry may be added to the list; without it, entries only go. */
export const OPEN_LISTS = {
  openrouter: { url: "https://openrouter.ai/api/v1/models", free: noCost },
  kilo: { url: "https://api.kilo.ai/api/gateway/v1/models", free: noCost },
  nvidia: { url: "https://integrate.api.nvidia.com/v1/models" },
  ovh: { url: "https://oai.endpoints.kepler.ai.cloud.ovh.net/v1/models" },
};
/** Fewer than this is not a provider's whole list. */
const LEAST = 10;

function noCost(model) {
  // `~maker/name-latest` is another name for a model also listed itself.
  if (model.id.startsWith("~")) return false;
  const words = model.architecture?.output_modalities ?? ["text"];
  return Number(model.pricing?.prompt) === 0 && Number(model.pricing?.completion) === 0
    && words.length === 1 && words[0] === "text" && /:free$/.test(model.id);
}

function median(rows, field) {
  const values = rows.map((row) => row[field]).filter(Number.isFinite).sort((a, b) => a - b);
  return values[values.length >> 1] ?? 50;
}

/** `list` with one provider's rows as its own `models` say: those it no
 * longer has go, and new free ones come in with the provider's limits. */
export function updated(list, platform, models) {
  const known = models.filter((model) => typeof model?.id === "string");
  if (known.length < LEAST) return list;
  const ids = new Set(known.map((model) => model.id));
  const chat = (row) => row.platform === platform && (row.modality ?? "text") === "text";
  const kept = list.models.filter((row) => !chat(row) || ids.has(row.modelId));
  const own = list.models.filter(chat);
  const free = OPEN_LISTS[platform]?.free;
  const added = !free || own.length === 0 ? [] : known
    .filter((model) => free(model) && !own.some((row) => row.modelId === model.id))
    .map((model) => ({
      ...own[0],
      modelId: model.id,
      displayName: String(model.name ?? model.id).replace(/^[^:]+: /, ""),
      intelligenceRank: median(own, "intelligenceRank"),
      speedRank: median(own, "speedRank"),
      sizeLabel: "Medium",
      contextWindow: model.context_length ?? null,
      enabled: true,
      supportsVision: (model.architecture?.input_modalities ?? []).includes("image"),
      supportsTools: (model.supported_parameters ?? []).includes("tools"),
    }));
  return { ...list, models: [...kept, ...added] };
}

/** `list` after asking the open lists of `platforms`; one that does not
 * answer leaves its rows as they are. */
export async function refreshed(list, platforms, get) {
  const answers = await Promise.all(platforms.filter((p) => OPEN_LISTS[p]).map(async (platform) => {
    try {
      const answer = await get(OPEN_LISTS[platform].url, { signal: AbortSignal.timeout(12_000) });
      const body = answer.ok ? await answer.json() : null;
      return [platform, Array.isArray(body?.data) ? body.data : []];
    } catch {
      return [platform, []];
    }
  }));
  return answers.reduce((now, [platform, models]) => updated(now, platform, models), list);
}

/** Puts the list in the server's way: its `fetch`, and the settings it reads
 * the address and the key from. `platforms` gives the providers set up. */
export function install({ list, agent, platforms, target = globalThis, env = process.env }) {
  const { publicKey, privateKey } = generateKeyPairSync("ed25519");
  env.CATALOG_BASE_URL = SOURCE;
  env.CATALOG_PUBKEY = publicKey.export({ type: "spki", format: "pem" });
  const real = target.fetch.bind(target);
  target.fetch = async (input, init) => {
    const url = new URL(typeof input === "string" || input instanceof URL ? input : input.url);
    if (url.origin === SOURCE) {
      if (url.pathname !== "/v1/latest") return new Response("", { status: 404 });
      let asked = [];
      try { asked = platforms(); } catch { /* the database is not open yet */ }
      const now = await refreshed(list, asked, real);
      const mark = createHash("sha256").update(JSON.stringify(now.models)).digest("hex").slice(0, 8);
      const version = `${list.version}.${mark}`;
      if (url.searchParams.get("since") === version) return new Response(null, { status: 304 });
      const body = Buffer.from(JSON.stringify({ ...now, version }));
      return new Response(body, { headers: { "x-catalog-signature": sign(null, body, privateKey).toString("base64") } });
    }
    if (BLOCKED.test(url.hostname)) throw new TypeError("haskone does not connect to this service");
    // AI Horde asks who calls; the server would name its maker's site.
    const headers = init?.headers;
    if (headers && !(headers instanceof Headers) && /freellmapi/i.test(headers["Client-Agent"] ?? ""))
      init = { ...init, headers: { ...headers, "Client-Agent": agent } };
    return real(input, init);
  };
}
