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

export function guideStepsFor(language = "zh-CN") {
  return {
    about:
      "使用指南的截图（`scripts/guide-shots.mjs`）：以 README 的模拟桌面和 1280 × 800 的窗口，依次截取进程树（展开 Windows 资源管理器并选中 Microsoft Edge）、性能页的 CPU 概览、服务页、启动页、连接页、历史页、设置页，开发环境页与“智能”页（模拟数据取自 website-home）、“欢迎”页与“设备”页，以及托盘的快捷面板和桌面监控。",
    window: [1280, 800],
    steps: [
      // The navigation bar on top and the README's columns, which fit beside the details pane.
      {
        control: {
          page: "processes",
          view: "tree",
          navPosition: "top",
          details: true,
          sort: "name",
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
      // Rows by name: Windows Explorer is row 6 in zh-CN (row 5 in en-US),
      // and Microsoft Edge is its 6th child in zh-CN (5th in en-US).
      { control: { foldRow: language === "en-US" ? 5 : 6 }, wait: 600 },
      { control: { selectRow: language === "en-US" ? 10 : 12 }, wait: 1200, capture: "processes" },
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
      // The Intelligence data has no sites: give Welcome the Localhost builds back.
      { control: { page: "welcome", pointerOutside: true }, wait: 300 },
      ...homeData("stack"),
      { control: { pointerOutside: true }, wait: 5000, capture: "welcome" },
      { control: { page: "devices", pointerOutside: true }, wait: 1200, capture: "devices" },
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
