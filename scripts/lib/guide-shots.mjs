import { readFileSync } from "node:fs";

// The user guide's screenshots (docs/images/guide/): the steps that take them
// from a test instance with the README's sample desktop. Each capture is saved
// as <name>-light.png and <name>-dark.png.

// Microsoft Edge (PID 9220 in the sample desktop) as the details pane shows it.
const edge = {
  pid: 9220,
  accessible: true,
  commandLine: '"C:\\Program Files (x86)\\Microsoft\\Edge\\Application\\msedge.exe" --profile-directory=Default',
  user: "CONTOSO\\user",
  integrity: "medium",
  elevated: false,
  architecture: "x64",
  priorityClass: "normal",
  version: {
    description: "Microsoft Edge",
    company: "Microsoft Corporation",
    productName: "Microsoft Edge",
    fileVersion: "131.0.2903.70",
  },
};

// The README's sample desktop with the readings the details pane shows for
// Microsoft Edge that the sample lacks: its children, how long it has run and
// its I/O and memory priorities.
export function guideFixture(fixture) {
  const { processes, timestamp } = fixture.snapshot;
  const row = processes.find((p) => p.pid === edge.pid);
  Object.assign(row, {
    children: processes.filter((p) => p.ppid === edge.pid).length,
    runtime: timestamp - row.createTime,
    ioPriority: "normal",
    memoryPriority: "normal",
  });
  // The app itself, under this product's name.
  for (const p of processes)
    for (const [key, value] of Object.entries(p))
      if (typeof value === "string" && /argus/i.test(value)) p[key] = value.replaceAll(/argus/gi, "haskone");
  return fixture;
}

// The made-up readings the website's pictures use for the Localhost and
// Intelligence pages (website-home.json): its data and sample steps for a
// page, without its theme switches and captures, which guide-shots runs itself.
function homeData(page) {
  const home = JSON.parse(readFileSync(new URL("../../tools/window-probe/steps/website-home.json", import.meta.url), "utf8"));
  const out = [];
  let current = null;
  for (const step of home.steps) {
    const control = step.control ?? {};
    if (control.page) current = control.page;
    if (current !== page) continue;
    const keys = Object.keys(control);
    if (keys.length && keys.every((key) => key === "data" || key === "sample")) out.push(step);
  }
  if (!out.length) throw Error("website-home.json has no data for the " + page + " page");
  return out;
}

// The Localhost page's stack with haskone AI running next to it, as Welcome
// shows both.
function withAi(steps) {
  const ai = haskData().devStack;
  return steps.map((step) => {
    const stack = step.control?.data?.devStackFindings;
    if (!stack) return step;
    const both = { ...stack, aiRunning: true, servers: [...stack.servers, ...ai.servers] };
    return { ...step, control: { ...step.control, data: { ...step.control.data, devStackFindings: both } } };
  });
}

// hask's page before a question is asked: the models of the website's Models
// picture, and no messages yet.
function haskData() {
  const home = JSON.parse(readFileSync(new URL("../../tools/window-probe/steps/website-home.json", import.meta.url), "utf8"));
  const data = home.steps.map((step) => step.control?.data).find((data) => data?.devAiRouter?.chat);
  if (!data) throw Error("website-home.json has no models for hask's page");
  const { devStack, devAiRouter } = data;
  return { devStack, devAiRouter: { ...devAiRouter, chat: { running: false, said: [] } } };
}

// The Routing page while haskone AI is shared: the sample of its own steps.
function sharingData() {
  const steps = JSON.parse(readFileSync(new URL("../../tools/window-probe/steps/devices-page.json", import.meta.url), "utf8")).steps;
  return steps[0].control.data;
}

export function guideStepsFor(language = "zh-CN") {
  return {
    about:
      "使用指南的截图（`scripts/guide-shots.mjs`）：以 README 的模拟桌面和 1280 × 800 的窗口，依次截取进程树（展开 Windows 资源管理器并选中 Microsoft Edge）、性能页的 CPU 概览、服务页、启动页、连接页、历史页、设置页，开发环境页、“智能”页与 hask 页（模拟数据取自 website-home）、“欢迎”页与“路由”页的“共享”和“设备”标签，以及托盘的快捷面板和桌面监控。",
    window: [1280, 800],
    steps: [
      // The navigation bar on top and the README's columns, which fit beside the details pane.
      {
        control: {
          page: "processes",
          view: "apps",
          navPosition: "top",
          details: true,
          pointerOutside: true,
          preference: {
            processColumns: {
              selected: ["name", "pid", "cpu", "mem", "diskRead", "diskWrite", "net", "gpu"],
              overrides: { name: 304 },
            },
          },
          data: { "details:9220:1792249516547": edge },
        },
        wait: 1500,
      },
      // Sorted in a step of its own: one with the page change keeps the saved order.
      // The overview is the first picture of the guide and the home page's.
      { control: { sort: "name", pointerOutside: true }, wait: 900, capture: "overview" },
      { control: { view: "tree", pointerOutside: true }, wait: 900 },
      // Rows by name, counted from 0: Windows Explorer is row 2 in zh-CN (Latin
      // names come first; row 5 in en-US), and Microsoft Edge its 4th child
      // in zh-CN (5th in en-US).
      { control: { foldRow: language === "en-US" ? 5 : 2 }, wait: 600 },
      { control: { selectRow: language === "en-US" ? 10 : 6 }, wait: 1200, capture: "processes" },
      { control: { page: "performance" }, wait: 1200, capture: "performance" },
      { control: { page: "services" }, wait: 1000, capture: "services" },
      { control: { page: "startup" }, wait: 1000, capture: "startup" },
      { control: { page: "network" }, wait: 1500, capture: "connections" },
      { control: { page: "history" }, wait: 1500, capture: "history" },
      { control: { page: "settings" }, wait: 1000, capture: "settings" },
      { control: { page: "stack", pointerOutside: true }, wait: 600 },
      ...homeData("stack"),
      { control: { pointerOutside: true }, wait: 900, capture: "localhost" },
      { control: { page: "ai", pointerOutside: true }, wait: 500 },
      ...homeData("ai"),
      { control: { pointerOutside: true }, wait: 900, capture: "intelligence" },
      { control: { page: "chat", pointerOutside: true, data: haskData() }, wait: 1200, capture: "hask" },
      // The Intelligence data has no sites: give Welcome the Localhost builds back.
      { control: { page: "welcome", pointerOutside: true }, wait: 300 },
      ...withAi(homeData("stack")),
      { control: { pointerOutside: true }, wait: 5000, capture: "welcome" },
      { control: { page: "devices", pointerOutside: true, data: sharingData() }, wait: 1200, capture: "routing" },
      { control: { clickAnchor: "devices-nav-devices", pointerOutside: true }, wait: 900, capture: "devices" },
      { control: { trayFlyout: "panel" }, wait: 900, captureFlyout: "tray-panel" },
      { control: { trayFlyout: "close" }, wait: 500 },
      {
        control: { desktopMonitor: { enabled: true } },
        wait: 1800,
        captureWindow: {
          name: "desktop-monitor",
          class: "Zed::Window",
          title: language === "en-US" ? "Desktop monitor" : "桌面监控",
        },
      },
    ],
  };
}

export const guideSteps = guideStepsFor("zh-CN");
