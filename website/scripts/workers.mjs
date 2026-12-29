// The Cloudflare configuration of each service, named after the active brand
// and routed on its domain (brands/<brand>/brand.json `homepage`). Written to
// target/official-web/cloudflare/ by the deployment (deploy.mjs), or by hand:
//
//   node website/scripts/workers.mjs
import { join } from "node:path";
import { pathToFileURL } from "node:url";
import { put, workDir } from "./paths.mjs";

export const services = ["downloads", "updates", "site", "www"];
const hosts = { downloads: "dl.", updates: "update.", site: "", www: "www." };
const names = { downloads: "downloads", updates: "updates", site: "website", www: "www" };

export function workerConfig(service, brand) {
  if (!services.includes(service)) throw Error("Unknown service: " + service);
  if (!brand.homepage) throw Error("The brand has no homepage to deploy to.");
  const files = service === "downloads" || service === "updates";
  return {
    name: `${brand.executable}-${names[service]}`,
    compatibility_date: "2026-11-03",
    workers_dev: false,
    preview_urls: false,
    routes: [{ pattern: hosts[service] + new URL(brand.homepage).hostname, custom_domain: true }],
    assets: {
      directory: "../dist/" + service,
      ...(files ? { html_handling: "none", not_found_handling: "none" } : {}),
      ...(service === "site" ? { html_handling: "force-trailing-slash", not_found_handling: "404-page" } : {}),
    },
  };
}

/** Writes a service's configuration; resolves to its path. */
export async function writeWorkerConfig(service, brand) {
  await put(join(workDir, "cloudflare"), service + ".json", JSON.stringify(workerConfig(service, brand), null, 2) + "\n");
  return `target/official-web/cloudflare/${service}.json`;
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  const { brand } = await import("./release.mjs");
  for (const service of services) console.log(await writeWorkerConfig(service, brand));
}
