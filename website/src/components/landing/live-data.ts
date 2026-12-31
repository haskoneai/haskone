// The made-up readings behind the home page's live demo (HeroLive.tsx). Every
// reading comes from its sample number, so the server and the browser draw the
// same first frame and nothing repeats in a loop.

/** Points of a curve: the 61 of the last minute, one before them and two after, all hidden, which shape its ends. */
export const POINTS = 64;
/** The point at the curve's right edge, whose value the figures show. */
export const EDGE = 61;

export const servers = [
  { id: "php", name: "PHP", version: "8.4.29", detail: "Ports 9100–9102 · 3 processes", load: 1.6, swing: 2.4, memory: 90.6 },
  { id: "mariadb", name: "MariaDB", version: "11.8.10", detail: "Port 3306", load: 1.1, swing: 3.2, memory: 126.4 },
  { id: "apache", name: "Apache HTTP Server", version: "2.4.72", detail: "Port 80", load: 0.4, swing: 1.1, memory: 26.6 },
] as const;
export const programs = [
  { id: "router", name: "{product} AI", load: 2, swing: 14, gpu: 2.6, memory: 0.04 },
  { id: "claude", name: "Claude Code", load: 9, swing: 18, gpu: 0.2, memory: 4.4 },
  { id: "openai", name: "Codex CLI", load: 1.5, swing: 8, gpu: 0.1, memory: 0.38 },
  { id: "cursor", name: "Cursor", load: 0.8, swing: 4, gpu: 1.2, memory: 0.92 },
] as const;
export const processes = [
  { id: "code", name: "Visual Studio Code", file: "Code.exe", pid: 9312, count: 15, load: 6, swing: 20, memory: 3.12 },
  { id: "chrome", name: "Google Chrome", file: "chrome.exe", pid: 7704, count: 22, load: 4, swing: 16, memory: 2.84 },
  { id: "node", name: "Node.js", file: "node.exe", pid: 15208, count: 3, load: 2, swing: 9, memory: 0.61 },
  { id: "claude", name: "Claude Code", file: "claude.exe", pid: 18220, count: 2, load: 2, swing: 9, memory: 0.74 },
  { id: "mysqld", name: "MariaDB", file: "mysqld.exe", pid: 6120, count: 1, load: 1, swing: 4, memory: 0.12 },
  { id: "dwm", name: "Desktop Window Manager", file: "dwm.exe", pid: 1604, count: 1, load: 1, swing: 2.5, memory: 0.14 },
  { id: "explorer", name: "Windows Explorer", file: "explorer.exe", pid: 8844, count: 1, load: 0.2, swing: 1.6, memory: 0.31 },
  { id: "terminal", name: "Windows Terminal", file: "WindowsTerminal.exe", pid: 11036, count: 4, load: 0.1, swing: 1.2, memory: 0.19 },
  { id: "spotify", name: "Spotify", file: "Spotify.exe", pid: 17962, count: 5, load: 0.2, swing: 1, memory: 0.21 },
  { id: "update", name: "Service host: Windows Update", file: "svchost.exe", pid: 3190, count: 1, load: 0, swing: 1.4, memory: 0.03 },
  { id: "system", name: "System", file: "", pid: 4, count: 1, load: 0.2, swing: 0.6, memory: 0.01 },
] as const;

const hash = (a: number, b: number) => {
  let x = Math.imul(a + 0x9e37, 0x85ebca6b) ^ Math.imul(b + 1, 0xc2b2ae35);
  x = Math.imul(x ^ (x >>> 13), 0x27d4eb2f);
  return ((x ^ (x >>> 15)) >>> 0) / 2 ** 32;
};
const seedOf = (name: string) => [...name].reduce((seed, letter) => (Math.imul(seed, 31) + letter.charCodeAt(0)) | 0, 7);
/** From 0 to 1: slow swells with a little unrest on top. */
export function noise(name: string, n: number) {
  const seed = seedOf(name);
  const wave = (period: number, salt: number) => {
    const at = Math.floor(n / period),
      t = n / period - at,
      s = t * t * (3 - 2 * t);
    return hash(seed + salt, at) * (1 - s) + hash(seed + salt, at + 1) * s;
  };
  return 0.55 * wave(11, 1) + 0.3 * wave(4, 2) + 0.15 * hash(seed + 3, n);
}
const swell = (name: string, n: number, load: number, swing: number) => load + swing * Math.max(0, noise(name, n) * 1.5 - 0.35);

export type Power = "on" | "starting" | "stopping" | "off";
export interface Demo {
  /** The number of the newest sample. */
  n: number;
  power: Power;
  /** Samples since the last start or stop was asked for. */
  age: number;
  /** Which servers run, in the order of `servers`. */
  up: boolean[];
  /** Seconds since the server was started. */
  uptime: number;
  /** Whether all AI is paused. */
  paused: boolean;
  /** Whether haskone AI runs; it starts and stops apart from the servers. */
  ai: boolean;
  requests: number;
  aiRequests: number;
  tokens: number;
  series: Record<string, number[]>;
}

// When each server follows the button, in samples: the database first and the
// web server last on a start, the other way round on a stop.
const startsAt: Record<string, number> = { mariadb: 1, php: 2, apache: 3 };
const stopsAt: Record<string, number> = { apache: 1, php: 2, mariadb: 3 };

function sample(n: number, up: boolean[], paused: boolean): Record<string, number> {
  const out: Record<string, number> = {};
  servers.forEach((server, i) => {
    out["s:" + server.id] = up[i] ? swell("s" + server.id, n, server.load, server.swing) : 0;
    out["sm:" + server.id] = up[i] ? server.memory * (1 + 0.05 * noise("sm" + server.id, n)) : 0;
  });
  for (const program of programs) {
    const off = paused && program.id === "router";
    out["a:" + program.id] = off ? 0 : swell("a" + program.id, n, program.load, program.swing);
    out["am:" + program.id] = off ? 0 : program.memory * (1 + 0.06 * noise("am" + program.id, n));
  }
  let cpu = 3;
  for (const process of processes) cpu += out["p:" + process.id] = swell("p" + process.id, n, process.load, process.swing);
  out.cpu = Math.min(98, cpu);
  out.memory = 14.2 + 1.4 * noise("memory", n);
  out.disk = swell("disk", n, 0.4, 32);
  out.network = swell("network", n, 0.1, 3.4);
  out.gpu = swell("gpu", n, 6, 34);
  return out;
}

export function firstDemo(): Demo {
  const n = 400,
    up = servers.map(() => true),
    series: Record<string, number[]> = {};
  for (let i = n - POINTS + 1; i <= n; i++)
    for (const [key, value] of Object.entries(sample(i, up, false))) (series[key] ??= []).push(value);
  return { n, power: "on", age: 0, up, uptime: 8040, paused: false, ai: true, requests: 186, aiRequests: 1553, tokens: 5_512_400, series };
}

export type Action = { type: "tick" } | { type: "power" } | { type: "pause" } | { type: "ai" };
export function step(demo: Demo, action: Action): Demo {
  if (action.type === "pause") return { ...demo, paused: !demo.paused };
  if (action.type === "ai") return { ...demo, ai: !demo.ai };
  if (action.type === "power") {
    if (demo.power === "on") return { ...demo, power: "stopping", age: 0 };
    if (demo.power === "off") return { ...demo, power: "starting", age: 0, uptime: 0 };
    return demo;
  }
  const n = demo.n + 1,
    age = demo.age + 1;
  let { power, up } = demo;
  if (power === "starting") {
    up = servers.map((server, i) => up[i] || age >= startsAt[server.id]);
    if (up.every(Boolean)) power = "on";
  } else if (power === "stopping") {
    up = servers.map((server, i) => up[i] && age < stopsAt[server.id]);
    if (!up.some(Boolean)) power = "off";
  }
  const next = sample(n, up, demo.paused || !demo.ai);
  const series = Object.fromEntries(Object.entries(demo.series).map(([key, values]) => [key, [...values.slice(1), next[key]]]));
  return {
    n,
    power,
    age,
    up,
    uptime: power === "off" ? 0 : demo.uptime + 1,
    paused: demo.paused,
    ai: demo.ai,
    requests: demo.requests + (power === "on" && noise("hits", n) > 0.5 ? 1 : 0),
    aiRequests: demo.aiRequests + (!demo.paused && demo.ai && noise("asks", n) > 0.62 ? 1 : 0),
    tokens: demo.tokens + Math.round(900 * noise("tokens", n)),
    series,
  };
}

/** Several curves added up, point by point. */
export const total = (demo: Demo, keys: string[]) =>
  Array.from({ length: POINTS }, (_, i) => keys.reduce((sum, key) => sum + demo.series[key][i], 0));

/**
 * The curve through the values, one unit per point, as the app joins readings:
 * monotone cubic interpolation (Fritsch–Carlson). `height` is the drawing's.
 */
export function curvePath(values: number[], max: number, height: number) {
  const ys = values.map((value) => height * (1 - Math.min(1, value / max)));
  const last = ys.length - 1;
  const d = ys.slice(1).map((y, i) => y - ys[i]);
  const m = ys.map((_, i) => (i === 0 ? d[0] : i === last ? d[last - 1] : d[i - 1] * d[i] <= 0 ? 0 : (d[i - 1] + d[i]) / 2));
  for (let i = 0; i < last; i++) {
    if (d[i] === 0) {
      m[i] = m[i + 1] = 0;
      continue;
    }
    const a = m[i] / d[i],
      b = m[i + 1] / d[i],
      s = a * a + b * b;
    if (s > 9) {
      m[i] = (3 / Math.sqrt(s)) * a * d[i];
      m[i + 1] = (3 / Math.sqrt(s)) * b * d[i];
    }
  }
  const f = (value: number) => Math.round(value * 100) / 100;
  let path = `M0 ${f(ys[0])}`;
  for (let i = 0; i < last; i++)
    path += `C${f(i + 1 / 3)} ${f(ys[i] + m[i] / 3)} ${f(i + 2 / 3)} ${f(ys[i + 1] - m[i + 1] / 3)} ${i + 1} ${f(ys[i + 1])}`;
  return path;
}
