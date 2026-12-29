// Exercise the public pages in a fresh headless browser profile and keep screenshots for review.
// Run it against a built preview (start-website.bat preview).
import assert from "node:assert/strict";
import { mkdir, readFile, writeFile } from "node:fs/promises";
import { join, resolve } from "node:path";
import { Browser } from "./browser.mjs";
import { workDir } from "./paths.mjs";

const base = new URL(process.argv[2] ?? "http://127.0.0.1:4321").origin;
const output = resolve(process.argv[3] ?? join(workDir, "review"));
await mkdir(output, { recursive: true });
const builtSite = JSON.parse(await readFile(join(workDir, "dist/input/site.json"), "utf8"));
const browser = await Browser.launch();
const results = [];
const violations =
  "window.argusCsp=[];document.addEventListener('securitypolicyviolation',e=>window.argusCsp.push([e.violatedDirective,e.blockedURI]));";
const state = (page) =>
  page.eval(() => ({
    theme: document.documentElement.dataset.theme,
    selected: document.querySelector("[data-site-theme]")?.dataset.siteTheme,
    stored: localStorage.getItem("argus-theme"),
    overflow: document.documentElement.scrollWidth - innerWidth,
  }));
// The theme button turns the page from light to dark and back.
const turn = (page) => page.eval(() => document.querySelector("[data-site-theme]").click());
const looks = (page, value) =>
  page.waitFor(
    (v) => document.documentElement.dataset.theme === v && document.querySelector("[data-site-theme]")?.dataset.siteTheme === v,
    value,
  );
async function clean(page, where) {
  assert.deepEqual(await page.eval(() => window.argusCsp), [], where + ": CSP violation");
  assert.deepEqual(page.consoleErrors, [], where + ": console errors");
}

try {
  for (const [width, height] of [
    [1440, 900],
    [768, 1024],
    [390, 844],
  ]) {
    const mobile = width < 500;
    const shot = (name) => join(output, name + "-" + width + ".jpg");

    // Without scripts the title, the first picture of the app and the questions are already there.
    const still = await browser.newPage({ width, height, mobile, reducedMotion: true });
    await still.send("Emulation.setScriptExecutionDisabled", { value: true });
    await still.goto(base + "/");
    const plain = await still.eval(() => ({
      title: document.querySelector("h1")?.textContent.trim(),
      pictures: document.querySelectorAll('.ld-shot[data-active] > img').length,
      live: !!document.querySelector(".ld-shot[data-active] .lv-table"),
      questions: document.querySelectorAll(".ld-faqs details").length,
    }));
    assert(plain.title && (plain.live || plain.pictures === 2) && plain.questions > 0, "The home page renders without scripts");
    await still.close();

    const page = await browser.newPage({ width, height, mobile, reducedMotion: true, scheme: "light" });
    await page.send("Page.addScriptToEvaluateOnNewDocument", { source: violations });

    // The theme follows the system until the button turns it; turning it back
    // to the system's own look follows the system again. The sizes share a profile: the choice of the
    // one before is forgotten first.
    await page.goto(base + "/");
    await page.eval(() => localStorage.removeItem("argus-theme"));
    await page.goto(base + "/");
    await looks(page, "light");
    await page.setMedia({ scheme: "dark", reducedMotion: true });
    await looks(page, "dark");
    await turn(page);
    await looks(page, "light");
    assert.equal((await state(page)).stored, "light");
    await turn(page);
    await looks(page, "dark");
    assert.equal((await state(page)).stored, "system");
    await page.setMedia({ scheme: "light", reducedMotion: true });
    await looks(page, "light");
    await turn(page);
    await looks(page, "dark");
    const home = await state(page);
    assert(home.theme === "dark" && home.stored === "dark" && home.overflow <= 0, "Home theme and width");
    const preserved = await page.eval(() => {
      const visible = selector => {
        const node = document.querySelector(selector);
        return !!node?.getClientRects().length && getComputedStyle(node).display !== "none";
      };
      return {
        search: visible(".mast-tools > [data-search-open]"),
        download: visible(".mast .mast-get"),
        language: visible(".mast .lang-trigger"),
        theme: visible(".mast .theme-button"),
      };
    });
    for (const control of ["search", "download", "language", "theme"])
      assert(preserved[control], `${width}px: missing header ${control}`);
    await page.screenshot(shot("home"));

    // The tabs above the picture open another page of the app, by pointer and by key.
    const active = () => document.querySelector(".ld-shot[data-active]")?.id;
    await page.waitFor(() => Object.keys(document.querySelector(".ld-tabs") ?? {}).some((key) => key.startsWith("__reactFiber")));
    const first = await page.eval(active);
    await page.eval(() => document.querySelectorAll('.ld-tabs [role="tab"]')[1].click());
    await page.waitFor((id) => document.querySelector(".ld-shot[data-active]")?.id !== id, first);
    const second = await page.eval(active);
    await page.eval(() => document.querySelector('.ld-tabs [aria-selected="true"]').focus());
    await page.key("ArrowRight", { code: "ArrowRight", keyCode: 39 });
    await page.waitFor((id) => document.querySelector(".ld-shot[data-active]")?.id !== id, second);
    const app = { tabs: [first, second, await page.eval(active)] };
    assert.equal(new Set(app.tabs).size, 3, "Each tab shows its own picture");
    await clean(page, "/");
    try {
      await page.screenshot(shot("home-full"), true);
    } catch {
      // Very tall captures can time out on slow machines; the first screen is kept.
    }

    // Documentation: the stored theme carries over, the sidebar opens a page, search finds text.
    await page.goto(base + "/docs/");
    assert.equal((await state(page)).theme, "dark");
    await page.screenshot(shot("docs"));
    // On narrow screens the sidebar is a drawer behind the menu button.
    const openSidebar = () =>
      page.eval(() => {
        const menu = [...document.querySelectorAll('button[aria-label="Open Sidebar"]')].find((b) => b.getClientRects().length);
        if (menu && !document.querySelector("#nd-sidebar-mobile[data-open], #nd-sidebar-mobile [data-open]")) menu.click();
      });
    const sidebarLink = (match) =>
      `[...document.querySelectorAll("#nd-sidebar a, #nd-sidebar-mobile a")].find((a) => a.getClientRects().length && (${match}))`;
    await openSidebar();
    await page.waitFor(new Function("return !!" + sidebarLink("true")));
    // Pages change in place: the marker below survives only if the document was not reloaded.
    await page.eval(() => (window.argusSamePage = true));
    const indexTitle = await page.eval(() => document.title);
    const target = await page.eval(
      new Function(
        "const link = " +
          sidebarLink('a.pathname.startsWith("/docs/") && a.pathname !== location.pathname') +
          "; link.click(); return link.pathname;",
      ),
    );
    await page.waitFor(
      ({ path, before }) => location.pathname === path && !!document.querySelector("#nd-page h1") && document.title !== before,
      { path: target, before: indexTitle },
    );
    const current = await page.eval(() => ({
      marked: [...document.querySelectorAll('#nd-sidebar a[data-active="true"], #nd-sidebar-mobile a[data-active="true"]')].find((a) => a.pathname.startsWith("/docs/"))?.pathname,
      inPlace: window.argusSamePage === true,
      title: document.title,
    }));
    assert.equal(current.marked, target, "The sidebar marks the open page");
    assert(current.inPlace, "Documentation pages change without reloading");
    assert((await state(page)).overflow <= 0, "Article width");
    await page.screenshot(shot("article"));

    // The edition selector at the top of the sidebar opens the same document in
    // the development edition and back.
    const swap = async (to) => {
      await openSidebar();
      await page.eval(() =>
        [...document.querySelectorAll("#nd-sidebar button, #nd-sidebar-mobile button")]
          .find((b) => b.getClientRects().length && /Stable|Development/.test(b.textContent))
          .click(),
      );
      await page.waitFor(
        (id) => [...document.querySelectorAll('[role="menu"] a')].some((a) => (id === "dev") === a.pathname.startsWith("/docs/dev/")),
        to,
      );
      return page.eval((id) => {
        const link = [...document.querySelectorAll('[role="menu"] a')].find(
          (a) => (id === "dev") === a.pathname.startsWith("/docs/dev/"),
        );
        link.click();
        return link.pathname;
      }, to);
    };
    const switched = await swap("dev");
    await page.waitFor((path) => location.pathname === path, switched);
    assert(switched === "/docs/dev/" + target.slice(6), "Edition switch keeps the document");
    await page.waitFor((path) => location.pathname === path, await swap("stable"));
    assert.equal(await page.eval(() => location.pathname), target);
    assert(await page.eval(() => window.argusSamePage === true), "Edition switch without reloading");
    await page.key("k", { code: "KeyK", keyCode: 75, modifiers: 2 });
    await page.waitFor(() => !!document.querySelector('[role="dialog"] input'));
    await page.type("privileged service");
    await page.waitFor(() => document.querySelectorAll('[role="dialog"] [role="option"]').length > 0, undefined, 20000);
    const hits = await page.eval(() => document.querySelectorAll('[role="dialog"] [role="option"]').length);
    await page.screenshot(shot("search"));
    // Enter opens the highlighted result in place once the list has settled.
    await page.waitFor(() => !!document.querySelector('[role="dialog"] [role="option"][aria-selected="true"]'));
    await new Promise((resolve) => setTimeout(resolve, 400));
    // Read before the key: the result can open before a later read, which would then wait for a change already made.
    const before = await page.eval(() => location.href);
    await page.key("Enter", { code: "Enter", keyCode: 13 });
    await page.waitFor((href) => location.href !== href && !document.querySelector('[role="dialog"] input'), before);
    assert(await page.eval(() => window.argusSamePage === true), "Search opens results without reloading");
    await clean(page, target);

    // Another language shows the same page in its own words.
    await page.goto(base + "/de/");
    assert.equal(await page.eval(() => document.documentElement.lang), "de-DE");
    assert.notEqual(await page.eval(() => document.querySelector("h1").textContent.trim()), plain.title);
    assert((await state(page)).overflow <= 0, "German home width");
    await clean(page, "/de/");

    // A chosen language opens from the root address; a link within the site
    // keeps the page asked for and offers the chosen one instead.
    await page.eval(() => localStorage.setItem("argus-language", "de"));
    await page.goto(base + "/");
    await page.waitFor(() => location.pathname === "/de/");
    await page.eval(() => { location.href = "/"; });
    await page.waitFor(() => location.pathname === "/" && document.querySelector(".language-offer")?.lang === "de-DE");
    await clean(page, "language choice");
    await page.eval(() => localStorage.removeItem("argus-language"));
    results.push({ width, theme: home.theme, app, article: target, searchResults: hits });
    await page.close();
  }
} finally {
  await writeFile(join(output, "results.json"), JSON.stringify(results, null, 2));
  await browser.close();
}
console.log(
  "Checked themes, the home page's tabs, documentation navigation and search at " +
    results.map((r) => r.width).join(", ") +
    " px. Screenshots: " +
    output,
);
