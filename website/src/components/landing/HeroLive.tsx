"use client";
import { useEffect, useId, useLayoutEffect, useReducer, useRef, useState, type CSSProperties, type ReactNode } from "react";
import "@/styles/hero-live-route.css";
import { Icon } from "@/components/site/Icon";
import { brand, branded, brandLogo } from "@/lib/brand";
import logos from "../../../content/logos.json";
import { HaskChat } from "./HaskChat";
import { curvePath, EDGE, firstDemo, POINTS, processes, programs, servers, step, total, type Demo } from "./live-data";

/*
 * The app's window as a working demo with made-up readings, in place of the
 * pictures (`hero` in public-settings.json). Like the pictures it shows the
 * English app in every language. It draws the pages the tabs above it name.
 */
type Go = (page: string) => void;
const percent = (value: number) => (value >= 10 ? value.toFixed(0) : value.toFixed(1)) + "%";
const megabytes = (value: number) => (value >= 1024 ? (value / 1024).toFixed(1) + " GB" : value.toFixed(1) + " MB");
const gigabytes = (value: number) => (value >= 1 ? value.toFixed(1) + " GB" : (value * 1024).toFixed(0) + " MB");
const count = (value: number) => value.toLocaleString("en-US");
const upTime = (s: number) => (s >= 3600 ? `${Math.floor(s / 3600)} h ${Math.floor((s % 3600) / 60)} min` : s >= 60 ? `${Math.floor(s / 60)} min ${s % 60} s` : `${s} s`);
const edge = (values: number[]) => values[EDGE];

const colours: Record<string, string> = {
  php: "#777bb3", mariadb: "var(--lv-sea)", apache: "#a0338a", laravel: "#ff2d20", wordpress: "#21759b", phpmyadmin: "#6c78af",
  nextdotjs: "var(--lv-ink)", vite: "#9135ff", claude: "#d97757", openai: "var(--lv-ink)", cursor: "var(--lv-ink-2)",
  googlegemini: "#8e75b2", meta: "#0467df", mistralai: "#fa520f", qwen: "#615ced",
};
function Logo({ id }: { id: string }) {
  if (id === "router") return <img className="lv-logo" src={brandLogo} alt="" />;
  return (
    <svg className="lv-logo" viewBox="0 0 24 24" aria-hidden="true" fill={colours[id]}>
      <path d={(logos as Record<string, string>)[id]} />
    </svg>
  );
}

const height = 100;
// A minute of readings. The drawing is wider than its frame and slides one
// reading to the left until the next one comes.
function Curve({ demo, values, max, colour, moving }: { demo: Demo; values: number[]; max: number; colour: string; moving: boolean }) {
  const svg = useRef<SVGSVGElement>(null);
  const id = useId();
  const line = curvePath(values, max, height);
  useLayoutEffect(() => {
    if (!moving || matchMedia("(prefers-reduced-motion: reduce)").matches) return;
    const slide = svg.current?.animate([{ transform: "none" }, { transform: `translateX(${-100 / (POINTS - 1)}%)` }], { duration: 1000, fill: "forwards" });
    return () => slide?.cancel();
  }, [demo.n, moving]);
  return (
    <span className="lv-curve" style={{ "--c": colour } as CSSProperties} aria-hidden="true">
      <svg ref={svg} viewBox={`0 0 ${POINTS - 1} ${height}`} preserveAspectRatio="none">
        <linearGradient id={id} x2="0" y2="1">
          <stop stopColor={colour} stopOpacity=".3" />
          <stop offset="1" stopColor={colour} stopOpacity=".04" />
        </linearGradient>
        <path d={`${line}V${height}H0Z`} fill={`url(#${id})`} />
        <path d={line} fill="none" stroke={colour} strokeWidth="1.5" vectorEffect="non-scaling-stroke" />
      </svg>
    </span>
  );
}

function Tile({ name, value, note, children, onClick }: { name: string; value: ReactNode; note: ReactNode; children?: ReactNode; onClick?: () => void }) {
  const inside = (
    <>
      <span className="lv-tile-text">
        <span>{name}</span>
        <b>{value}</b>
        <span>{note}</span>
      </span>
      {children}
    </>
  );
  return onClick ? <button type="button" className="lv-tile" onClick={onClick}>{inside}</button> : <div className="lv-tile">{inside}</div>;
}
const Dot = ({ on, wait }: { on: boolean; wait?: boolean }) => <i className="lv-dot" data-on={on || undefined} data-wait={wait || undefined} />;
const Group = ({ name, size }: { name: string; size: number }) => (
  <div className="lv-group">
    {name} <span>{size}</span>
  </div>
);
function SubTabs({ items, page, go }: { items: [label: string, page?: string][]; page: string; go: Go }) {
  return (
    <div className="lv-sub">
      {items.map(([label, to]) =>
        to ? (
          <button key={label} type="button" aria-pressed={to === page} onClick={() => go(to)}>
            {label}
          </button>
        ) : (
          <span key={label}>{label}</span>
        ),
      )}
    </div>
  );
}

interface PageProps {
  demo: Demo;
  page: string;
  go: Go;
  moving: boolean;
  power: () => void;
  pause: () => void;
  ai: () => void;
}

const projects = [
  ["contoso-shop", "Laravel", "laravel", "PHP 8.3"],
  ["fabrikam-blog", "WordPress", "wordpress", "PHP 8.4.29"],
  ["phpmyadmin", "phpMyAdmin", "phpmyadmin", "PHP 8.4.29"],
  ["tailspin-web", "Next.js", "nextdotjs", "Node app on port 3100"],
  ["wingtip-ui", "Vite", "vite", "Apache HTTP Server 2.4.72"],
];
function Localhost({ demo, page, go, moving, power }: PageProps) {
  const cpu = total(demo, servers.map((server) => "s:" + server.id));
  const memory = total(demo, servers.map((server) => "sm:" + server.id));
  const running = demo.up.filter(Boolean).length;
  const on = demo.power === "on" || demo.power === "stopping";
  const busy = demo.power === "starting" || demo.power === "stopping";
  const word = { on: "Server running", starting: "Starting…", stopping: "Stopping…", off: "Server stopped" }[demo.power];
  return (
    <>
      <div className="lv-bar">
        <SubTabs page={page} go={go} items={[["Overview", "localhost"], ["Builds", "projects"], ["Issues"], ["Software"], ["Config"]]} />
        <button type="button" className={"lv-btn " + (on ? "is-stop" : "is-main")} aria-disabled={busy} onClick={power}>
          {on ? "Stop" : "Start"} Localhost
        </button>
        {page === "projects" ? <span className="lv-btn is-main">New build</span> : <span className="lv-btn">Open in browser</span>}
        <span className="lv-btn">{page === "projects" ? "Open builds folder" : "Logs"}</span>
      </div>
      {page === "projects" ? (
        <>
          <div className="lv-tiles is-five">
            <Tile name="Builds" value="5" note="*.test" />
            <Tile name="Requests today" value={count(demo.requests)} note="Failed: 0" />
            <Tile name="Issues" value="0" note="No issues found." />
            <Tile name="Local domain" value=".test" note="On · HTTPS on" />
            <Tile name="Databases" value="180.0 MB" note="MariaDB 11.8.10" />
          </div>
          <div className="lv-table lv-projects">
            <div className="lv-head">
              <span>Name</span>
              <span>Status</span>
              <span>Built with</span>
              <span>Runs on</span>
              <span>Address</span>
            </div>
            <Group name="Builds" size={projects.length} />
            {projects.map(([name, kind, logo, runs]) => (
              <div className="lv-row" key={name}>
                <span className="lv-name">
                  <Logo id={logo} />
                  {name}
                </span>
                <span>
                  <Dot on={demo.up[2]} /> {demo.up[2] ? "Running" : "Stopped"}
                </span>
                <em>{kind}</em>
                <em>{runs}</em>
                <em>https://{name}.test</em>
                <span className="lv-btn is-small">Open in {brand.productName} Studio</span>
              </div>
            ))}
          </div>
        </>
      ) : (
        <>
          <p className="lv-state">
            <Dot on={demo.power === "on"} wait={busy} /> <b>{word}</b>
            <span>{demo.power === "on" ? `http://localhost · Up time ${upTime(demo.uptime)}` : demo.power === "off" ? "Press Start to run your projects." : ""}</span>
          </p>
          <div className="lv-tiles">
            <Tile name="Servers" value={running} note={`of ${servers.length} running`} />
            <Tile name="CPU" value={percent(edge(cpu))} note={`Peak ${percent(Math.max(...cpu.slice(1, EDGE + 1)))}`}>
              <Curve demo={demo} values={cpu} max={14} colour="var(--series-cpu)" moving={moving} />
            </Tile>
            <Tile name="Memory" value={megabytes(edge(memory))} note={`Peak ${megabytes(Math.max(...memory.slice(1, EDGE + 1)))}`}>
              <Curve demo={demo} values={memory} max={320} colour="var(--series-mem)" moving={moving} />
            </Tile>
            <Tile name="Requests today" value={count(demo.requests)} note="Failed: 0" />
            <Tile name="Issues" value="0" note="No issues found." />
            <Tile name="Builds" value="5" note="*.test" onClick={() => go("projects")} />
            <Tile name="Databases" value="180.0 MB" note="MariaDB 11.8.10" />
            <Tile name="Disk space" value="1.2 GB" note="Without builds" />
          </div>
          <div className="lv-table lv-servers">
            <div className="lv-head">
              <span>Name</span>
              <span>Status</span>
              <span>Details</span>
              <span>CPU</span>
              <span>Memory</span>
            </div>
            <Group name="Servers" size={servers.length} />
            {servers.map((server, i) => {
              const up = demo.up[i];
              const wait = up ? demo.power === "stopping" : demo.power === "starting";
              return (
                <div className="lv-row" key={server.id}>
                  <span className="lv-name">
                    <Logo id={server.id} />
                    {server.name}
                  </span>
                  <span>
                    <Dot on={up} wait={wait} /> {wait ? (up ? "Stopping" : "Starting") : up ? "Running" : "Stopped"}
                  </span>
                  <em>
                    {server.version} · {server.detail}
                  </em>
                  <span>{up ? percent(edge(demo.series["s:" + server.id])) : "—"}</span>
                  <span>{up ? megabytes(demo.series["sm:" + server.id][POINTS - 1]) : "—"}</span>
                </div>
              );
            })}
          </div>
        </>
      )}
    </>
  );
}

const models = [
  ["Gemini 2.5 Flash", "googlegemini", "Google AI Studio", "1.0M"],
  ["Llama 3.3 70B", "meta", "Groq", "131.1K"],
  ["GPT-oss 120B", "openai", "Groq", "131.1K"],
  ["Mistral Small", "mistralai", "Mistral", "131.1K"],
  ["Qwen3 Coder", "qwen", "OpenRouter", "131.1K"],
];
const orders = ["Balanced", "Smartest", "Fastest", "Most reliable", "My order"];
function Intelligence({ demo, page, go, moving, pause, ai }: PageProps) {
  const [chosen, choose] = useState("router");
  const [off, setOff] = useState<string[]>([]);
  const [order, setOrder] = useState(orders[0]);
  const shown = programs.filter((program) => !((demo.paused || !demo.ai) && program.id === "router"));
  const picked = shown.some((program) => program.id === chosen) ? shown.filter((program) => program.id === chosen) : shown;
  const all = picked === shown;
  const on = demo.ai && !demo.paused;
  const sum = (list: readonly (typeof programs)[number][], key: string) => total(demo, list.map((program) => key + program.id));
  const cpu = sum(picked, "a:"),
    memory = sum(picked, "am:");
  const gpu = cpu.map((_, i) => Math.min(100, picked.reduce((value, program) => value + demo.series["a:" + program.id][i] * program.gpu, 0)));
  const top = all ? 8 : Math.max(0.1, picked[0].memory * 1.25);
  const charts: [string, string, number[], number, string][] = [
    ["CPU", all ? "50 %" : "30 %", cpu, all ? 50 : 30, "var(--series-cpu)"],
    ["GPU", "100 %", gpu, 100, "var(--series-gpu)"],
    ["Memory", gigabytes(top), memory, top, "var(--series-mem)"],
  ];
  return (
    <>
      <div className="lv-bar">
        <SubTabs
          page={page}
          go={go}
          items={[["Overview", "intelligence"], ["Models", "models"], ["Usage"], ["Activity"], ["Agents"], ["System insights"]]}
        />
        {!demo.paused && (
          <button type="button" className={"lv-btn " + (demo.ai ? "is-stop" : "is-main")} onClick={ai}>
            {demo.ai ? "Stop" : "Start"} {brand.productName} AI
          </button>
        )}
        <button type="button" className={"lv-btn" + (demo.paused ? " is-main" : "")} onClick={pause}>
          {demo.paused ? "Resume AI" : "Pause all AI"}
        </button>
      </div>
      {page === "models" ? (
        <>
          <div className="lv-bar">
            <span className="lv-quiet">Pick models by</span>
            <div className="lv-sub">
              {orders.map((name) => (
                <button key={name} type="button" aria-pressed={name === order} onClick={() => setOrder(name)}>
                  {name}
                </button>
              ))}
            </div>
          </div>
          <div className="lv-table lv-models">
            <div className="lv-head">
              <span>Name</span>
              <span>Provider</span>
              <span>Context</span>
              <span>Free allowance</span>
              <span>In use</span>
            </div>
            {[models.slice(0, 3), models.slice(3)].map((list, i) => (
              <div key={i}>
                <Group name={i ? "Needs an API key" : "Ready to use"} size={list.length} />
                {list.map(([name, logo, provider, context]) => (
                  <div className="lv-row" key={name}>
                    <span className="lv-name">
                      <Logo id={logo} />
                      {name}
                    </span>
                    <em>{provider}</em>
                    <em>{context}</em>
                    <em>1000/day</em>
                    {i ? (
                      <span className="lv-btn is-small">Add key</span>
                    ) : (
                      <button
                        type="button"
                        role="switch"
                        className="lv-switch"
                        aria-label={name}
                        aria-checked={!off.includes(name)}
                        onClick={() => setOff((list) => (list.includes(name) ? list.filter((other) => other !== name) : [...list, name]))}
                      />
                    )}
                  </div>
                ))}
              </div>
            ))}
          </div>
        </>
      ) : (
        <>
          <p className="lv-state">
            <Dot on={on} wait={demo.paused} /> <b>{demo.paused ? "AI is paused" : `${brand.productName} AI is ${on ? "on" : "off"}`}</b>
            <span>{on ? "http://127.0.0.1:31415/v1" : demo.paused ? "" : "It starts and stops apart from Localhost."}</span>
          </p>
          <div className="lv-split">
            <div className="lv-list">
              {[...shown, { id: "all", name: "All AI" }].map(({ id, name }) => {
                const list = id === "all" ? shown : shown.filter((program) => program.id === id);
                const load = sum(list, "a:");
                return (
                  <button key={id} type="button" aria-pressed={all ? id === "all" : id === chosen} onClick={() => choose(id)}>
                    {id === "all" ? <Icon name="spark" size={18} className="lv-logo" /> : <Logo id={id} />}
                    <span>
                      {branded(name)}
                      <em>
                        {percent(edge(load))} · {gigabytes(edge(sum(list, "am:")))}
                      </em>
                    </span>
                    <span className="lv-mini">
                      <Curve demo={demo} values={load} max={id === "all" ? 50 : 30} colour="var(--series-cpu)" moving={moving} />
                    </span>
                  </button>
                );
              })}
            </div>
            <div className="lv-detail">
              <h3>{all ? "All AI" : branded(picked[0].name)}</h3>
              <div className="lv-charts">
                {charts.map(([name, scale, values, max, colour]) => (
                  <figure key={name}>
                    <figcaption>
                      {name} <span>{scale}</span>
                    </figcaption>
                    <div className="lv-plot" style={{ "--c": colour } as CSSProperties}>
                      <Curve demo={demo} values={values} max={max} colour={colour} moving={moving} />
                    </div>
                  </figure>
                ))}
              </div>
              <dl>
                {[
                  ["AI programs", String(picked.length)],
                  ["CPU", percent(edge(cpu))],
                  ["GPU", percent(edge(gpu))],
                  ["Memory", gigabytes(edge(memory))],
                  ...(all ? [["Agent tokens", (demo.tokens / 1e6).toFixed(3) + "M"], ["Requests", count(demo.aiRequests)]] : []),
                ].map(([name, value]) => (
                  <div key={name}>
                    <dt>{name}</dt>
                    <dd>{value}</dd>
                  </div>
                ))}
              </dl>
            </div>
          </div>
        </>
      )}
    </>
  );
}

const heat = (share: number) => ({ "--heat": `${Math.round(Math.min(1, share) * 60)}%` }) as CSSProperties;
function Processes({ demo, moving }: PageProps) {
  const [chosen, choose] = useState<string | null>(null);
  const load = (id: string) => edge(demo.series["p:" + id]);
  const rows = [...processes].sort((a, b) => load(b.id) - load(a.id));
  const now = (key: string) => edge(demo.series[key]);
  const strip: [string, string, string, string, number, string][] = [
    ["CPU", now("cpu").toFixed(0), "%", "cpu", 100, "var(--series-cpu)"],
    ["Memory", now("memory").toFixed(1), "/ 32.0 GB", "memory", 32, "var(--series-mem)"],
    ["Disk", now("disk").toFixed(1), "MB/s", "disk", 50, "var(--series-io)"],
    ["Network", now("network").toFixed(1), "MB/s", "network", 5, "var(--series-net)"],
    ["GPU", now("gpu").toFixed(0), "%", "gpu", 100, "var(--series-gpu)"],
  ];
  const process = processes.find((item) => item.id === chosen);
  return (
    <>
      <div className="lv-strip">
        {strip.map(([name, value, unit, key, max, colour]) => (
          <div key={name}>
            <span style={{ "--c": colour } as CSSProperties}>{name}</span>
            <p>
              <b>{value}</b> {unit}
            </p>
            <Curve demo={demo} values={demo.series[key]} max={max} colour={colour} moving={moving} />
          </div>
        ))}
      </div>
      <div className="lv-split is-right">
        <div className="lv-table lv-processes">
          <div className="lv-head">
            <span>Name</span>
            <span>PID</span>
            <span>CPU</span>
            <span>Memory</span>
          </div>
          {rows.map((row) => (
            <button type="button" className="lv-row" key={row.id} aria-pressed={row.id === chosen} onClick={() => choose(row.id === chosen ? null : row.id)}>
              <span className="lv-name">
                <Icon name="monitor" size={16} className="lv-logo" />
                {row.name}
                {row.count > 1 && <i>{row.count}</i>}
                <em>{row.file}</em>
              </span>
              <em>{row.count > 1 ? "" : row.pid}</em>
              <span style={heat(load(row.id) / 30)}>{percent(load(row.id))}</span>
              <span style={heat(row.memory / 4)}>{gigabytes(row.memory)}</span>
            </button>
          ))}
        </div>
        <div className="lv-detail">
          <h3>{process ? process.name : "This PC"}</h3>
          {process ? (
            <>
              <figure>
                <figcaption>
                  CPU <span>30 %</span>
                </figcaption>
                <div className="lv-plot" style={{ "--c": "var(--series-cpu)" } as CSSProperties}>
                  <Curve demo={demo} values={demo.series["p:" + process.id]} max={30} colour="var(--series-cpu)" moving={moving} />
                </div>
              </figure>
              <ul>
                <li><span>File</span>{process.file || "—"}</li>
                <li><span>PID</span>{process.pid}</li>
                <li><span>Processes</span>{process.count}</li>
                <li><span>Memory</span>{gigabytes(process.memory)}</li>
              </ul>
            </>
          ) : (
            <ul>
              <li><span>Processor</span>14 cores · 20 threads</li>
              <li><span>Memory</span>32 GB DDR5</li>
              <li><span>Storage</span>1.8 TB SSD (NVMe) · C:</li>
              <li><span>Network</span>Wi-Fi 6E</li>
              <li><span>Tip</span>Select a process to see its details.</li>
            </ul>
          )}
        </div>
      </div>
    </>
  );
}

const nav: [string, string?][] = [["Localhost", "localhost"], ["Intelligence", "intelligence"], [brand.aiName], ["Processes", "processes"], ["Resources"], ["Services"], ["Startup"], ["Connections"], ["Timeline"]];
const parents: Record<string, string> = { projects: "localhost", models: "intelligence" };
const pages: Record<string, (props: PageProps) => ReactNode> = { localhost: Localhost, projects: Localhost, intelligence: Intelligence, models: Intelligence, hask: HaskChat, processes: Processes };

export default function HeroLive({ page, go }: { page: string; go: Go }) {
  const [demo, act] = useReducer(step, null, firstDemo);
  const [held, hold] = useState(false);
  const [seen, setSeen] = useState(false);
  const box = useRef<HTMLDivElement>(null);
  // Readings come only while somebody can see them.
  useEffect(() => {
    let inView = false;
    const sync = () => setSeen(inView && !document.hidden);
    const observer = new IntersectionObserver(([entry]) => {
      inView = entry.isIntersecting;
      sync();
    });
    observer.observe(box.current!);
    document.addEventListener("visibilitychange", sync);
    return () => {
      observer.disconnect();
      document.removeEventListener("visibilitychange", sync);
    };
  }, []);
  const moving = seen && !held;
  useEffect(() => {
    if (!moving) return;
    const timer = setTimeout(() => act({ type: "tick" }), 1000);
    return () => clearTimeout(timer);
  }, [demo.n, moving]);
  const Page = pages[page] ?? Localhost;
  return (
    <div className="lv" lang="en" data-markdown="skip" ref={box}>
      <div className="lv-app">
        <div className="lv-nav">
          {nav.map(([label, to]) =>
            to ? (
              <button key={label} type="button" aria-pressed={to === (parents[page] ?? page)} onClick={() => go(to)}>
                {label}
              </button>
            ) : (
              <span key={label}>{label}</span>
            ),
          )}
        </div>
        <div className="lv-page">
          <Page demo={demo} page={page} go={go} moving={moving} power={() => act({ type: "power" })} pause={() => act({ type: "pause" })} ai={() => act({ type: "ai" })} />
        </div>
        <div className="lv-foot">
          <span>Demo with made-up data</span>
          <span>
            Threads <b>{count(2736 + (demo.n % 7) * 3)}</b>
          </span>
          <button type="button" onClick={() => hold(!held)}>
            <Dot on={!held} /> {held ? "Paused · Resume" : "Updates every 1 s · Pause"}
          </button>
        </div>
      </div>
    </div>
  );
}

/**
 * One of the pages above inside the restored app replica (LiveApp.tsx): the
 * Localhost, Intelligence and hask pages it lacks, with their own readings, which
 * move only while the page can be seen.
 */
export function LivePage({ start }: { start: "localhost" | "intelligence" | "hask" }) {
  const [page, setPage] = useState<string>(start);
  const [demo, act] = useReducer(step, null, firstDemo);
  const [seen, setSeen] = useState(false);
  const box = useRef<HTMLDivElement>(null);
  useEffect(() => {
    let inView = false;
    const sync = () => setSeen(inView && !document.hidden);
    const observer = new IntersectionObserver(([entry]) => {
      inView = entry.isIntersecting;
      sync();
    });
    observer.observe(box.current!);
    document.addEventListener("visibilitychange", sync);
    return () => {
      observer.disconnect();
      document.removeEventListener("visibilitychange", sync);
    };
  }, []);
  useEffect(() => {
    if (!seen) return;
    const timer = setTimeout(() => act({ type: "tick" }), 1000);
    return () => clearTimeout(timer);
  }, [demo.n, seen]);
  const Page = pages[page] ?? Localhost;
  return (
    <div className="lv lv-embed" lang="en" ref={box}>
      <div className="lv-app">
        <div className="lv-page">
          <Page demo={demo} page={page} go={setPage} moving={seen} power={() => act({ type: "power" })} pause={() => act({ type: "pause" })} ai={() => act({ type: "ai" })} />
        </div>
      </div>
    </div>
  );
}
