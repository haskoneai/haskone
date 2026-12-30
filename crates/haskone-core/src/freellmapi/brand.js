// The product's branding over FreeLLMAPI's dashboard, written by haskone
// into its copy of the dashboard on every start (changes are overwritten).
// It shows the product's name and logo where the dashboard shows its own,
// and adds a light/dark switch to the header that uses the dashboard's own
// theme setting (`theme` in localStorage: system, light or dark). Its
// Analytics page becomes the Dashboard, the page it opens on; the Routing
// page (sharing on the network) and the choice of cloud, local, free and
// paid models are the product's own.
(function () {
  "use strict";
  var NAME = __NAME__;
  var PRODUCT = __PRODUCT__;
  var AI = __AI__;
  var LOGO = __LOGO__;
  var SHARE_PORT = __SHARE_PORT__;
  // What the providers' models cost, as the app says (ai_router::Cost).
  var FREE_THEN_PAID = __FREE_THEN_PAID__;
  var PAID_ONLY = __PAID_ONLY__;
  // Logos by name, and which model family or service has which.
  var LOGOS = __LOGOS__;
  var FAMILIES = __FAMILIES__;
  var SERVICES = __SERVICES__;

  // The dashboard is the page it opens on. This runs before the dashboard's
  // own script, which would lead to the models.
  var HOME_PATH = "/analytics";
  var ROUTING_PATH = "/routing";
  // The address bar has the names the menu has; the dashboard's own script
  // knows its pages by others. It reads the address only as it starts, right
  // after it changed it, and on back and forward: there it finds its own, and
  // a moment later the bar shows ours.
  var ADDRESSES = [["/dashboard", HOME_PATH], ["/hask", "/playground"], ["/models/keys", "/keys"], ["/routing/agents", "/agents"]];
  var pushed = window.history.pushState, replaced = window.history.replaceState;
  function renamed(path, from, to) {
    for (var i = 0; i < ADDRESSES.length; i++) {
      var name = ADDRESSES[i][from];
      if (path === name || path.indexOf(name + "/") === 0) return ADDRESSES[i][to] + path.slice(name.length);
    }
    return path;
  }
  /** The page shown, by the dashboard's own path. */
  function shownPath() { return renamed(window.location.pathname, 0, 1); }
  function readdress(path) {
    if (path === window.location.pathname) return;
    replaced.call(window.history, window.history.state, "", path + window.location.search + window.location.hash);
  }
  function showOurs() { readdress(renamed(window.location.pathname, 1, 0)); }
  ["pushState", "replaceState"].forEach(function (name) {
    var native = name === "pushState" ? pushed : replaced;
    window.history[name] = function (state, title, url) {
      if (url == null) return native.call(window.history, state, title);
      var to = new URL(String(url), window.location.href);
      if (to.origin === window.location.origin) url = renamed(to.pathname, 0, 1) + to.search + to.hash;
      native.call(window.history, state, title, url);
      setTimeout(showOurs, 0);
    };
  });
  // Before the dashboard's own listener, which is added later.
  window.addEventListener("popstate", function () {
    readdress(shownPath());
    setTimeout(showOurs, 0);
  }, true);
  // `/shared` was the Routing page's name until 2026-12-30.
  readdress(window.location.pathname === "/" ? HOME_PATH : window.location.pathname === "/shared" ? ROUTING_PATH : shownPath());
  // Once the dashboard has read it.
  (function started() {
    var root = document.getElementById("root");
    if (root && root.childElementCount) setTimeout(showOurs, 0);
    else setTimeout(started, 50);
  })();
  function go(path) {
    window.history.pushState(null, "", path);
    window.dispatchEvent(new PopStateEvent("popstate"));
  }
  // The logo leads there too; left alone, its link goes to the models.
  document.addEventListener("click", function (event) {
    if (event.button || event.ctrlKey || event.metaKey || event.shiftKey) return;
    var link = event.target.closest && event.target.closest('header a[href="/"]');
    if (!link) return;
    event.preventDefault();
    event.stopPropagation();
    go(HOME_PATH);
  }, true);

  // A new key gets the product's name in front once it is stored (the
  // launcher's trigger), so the answer to making one is read back.
  var fetched = window.fetch;
  window.fetch = function (input, init) {
    var address = String(input && input.url ? input.url : input);
    var made = fetched.apply(window, arguments);
    if (!/\/api\/settings\/api-key\/regenerate$/.test(address)) return made;
    return made.then(function (answer) {
      if (!answer.ok) return answer;
      var headers = (init && init.headers) || (input && input.headers) || {};
      return fetched.call(window, address.replace(/\/regenerate$/, ""), { headers: headers });
    });
  };

  var KEY = "theme";
  var ORDER = ["system", "light", "dark"];
  var LABEL = { system: "System theme", light: "Light theme", dark: "Dark theme" };
  var ICONS =
    '<svg data-c="system" viewBox="0 0 16 16" aria-hidden="true"><rect x="2" y="3" width="12" height="8" rx="1.5"/><path d="M6 14h4M8 11v3"/></svg>' +
    '<svg data-c="light" viewBox="0 0 16 16" aria-hidden="true"><circle cx="8" cy="8" r="3"/><path d="M8 1.5v1.5M8 13v1.5M1.5 8H3M13 8h1.5M3.4 3.4l1 1M11.6 11.6l1 1M3.4 12.6l1-1M11.6 4.4l1-1"/></svg>' +
    '<svg data-c="dark" viewBox="0 0 16 16" aria-hidden="true"><path d="M13.5 9.5A5.5 5.5 0 0 1 6.5 2.5a5.5 5.5 0 1 0 7 7z"/></svg>';
  var dark = window.matchMedia("(prefers-color-scheme: dark)");

  function choice() {
    var stored = null;
    try { stored = localStorage.getItem(KEY); } catch (e) {}
    return stored === "light" || stored === "dark" ? stored : "system";
  }

  function apply(pick) {
    var isDark = pick === "dark" || (pick === "system" && dark.matches);
    var root = document.documentElement;
    root.classList.toggle("dark", isDark);
    root.style.colorScheme = isDark ? "dark" : "light";
    root.dataset.themeChoice = pick;
    var button = document.querySelector(".yk-theme");
    if (button) {
      var next = ORDER[(ORDER.indexOf(pick) + 1) % ORDER.length];
      button.dataset.pick = pick;
      button.title = LABEL[pick] + " (click for " + LABEL[next].toLowerCase() + ")";
      button.setAttribute("aria-label", button.title);
    }
  }

  function cycle() {
    var next = ORDER[(ORDER.indexOf(choice()) + 1) % ORDER.length];
    try { localStorage.setItem(KEY, next); } catch (e) {}
    apply(next);
    // The dashboard's own theme setting follows the stored value.
    try { window.dispatchEvent(new StorageEvent("storage", { key: KEY, newValue: next })); } catch (e) {}
  }

  // The name in any spelling, as a word of its own: not inside an address,
  // a package or a key (`freellmapi.co`, `npx freellmapi`, `freellmapi-…`
  // must keep working, so code samples are left alone too).
  var WORD = /(^|[^\w./@-])free\s?llm\s?api(?![\w./-])/gi;
  // Wording that speaks of free models only: the router takes paid keys and
  // local models too.
  var PHRASES = [
    [/\bone free-model gateway\b/g, "one AI gateway"],
    [/\bfree-model gateway\b/g, "AI gateway"],
    [/\b[Tt]he Playground\b/g, AI],
    [/\bOpen Playground\b/g, "Open " + AI],
    [/^Fastest path: configure Claude Code from the live catalog\.$/, "Let " + PRODUCT + " write a tool's settings, or enter the address and key below yourself."],
    [/^Connect coding tools to one AI gateway with generated, backup-safe configuration\.$/, "The assistants and coding tools on this PC that use your models."],
  ];
  function reword(text, title) {
    // The chat page is the product's assistant: its name in the menu and
    // as the page's title. The figures' own title names them, below the
    // Dashboard's top.
    if (/^\s*Playground\s*$/.test(text)) return text.replace("Playground", AI);
    if (/^\s*Analytics\s*$/.test(text)) return text.replace("Analytics", title ? "Activity" : "Dashboard");
    var out = text.replace(WORD, function (_, before) { return before + NAME; });
    for (var i = 0; i < PHRASES.length; i++) out = out.replace(PHRASES[i][0], PHRASES[i][1]);
    return out;
  }
  // Text the dashboard shows, outside code samples and form fields.
  var SKIP = /^(SCRIPT|STYLE|CODE|PRE|TEXTAREA|INPUT|KBD|SAMP)$/;
  var ATTRIBUTES = ["title", "aria-label", "placeholder", "alt"];
  function rename(root) {
    var walker = document.createTreeWalker(root, NodeFilter.SHOW_TEXT, null);
    var node;
    while ((node = walker.nextNode())) {
      var parent = node.parentNode;
      if (!parent || SKIP.test(parent.nodeName) || (parent.closest && parent.closest("code, pre"))) continue;
      var text = reword(node.nodeValue, parent.nodeName === "H1");
      if (text !== node.nodeValue) node.nodeValue = text;
    }
    var labelled = root.querySelectorAll("[title], [aria-label], [placeholder], [alt]");
    for (var i = 0; i < labelled.length; i++) {
      for (var j = 0; j < ATTRIBUTES.length; j++) {
        var value = labelled[i].getAttribute(ATTRIBUTES[j]);
        if (value && /free\s?llm\s?api|free-model/i.test(value)) {
          labelled[i].setAttribute(ATTRIBUTES[j], reword(value));
        }
      }
    }
    var title = reword(document.title);
    if (title !== document.title) document.title = title;
  }

  // The dashboard's mark is a dot before its name: the product's logo there.
  function logo() {
    var spans = document.querySelectorAll("span.font-semibold");
    for (var i = 0; i < spans.length; i++) {
      var dot = spans[i].previousElementSibling;
      if (spans[i].textContent === NAME && dot && dot.classList.contains("rounded-full")
          && dot.classList.contains("size-2")) {
        var mark = document.createElement("span");
        mark.className = "yk-logo";
        mark.setAttribute("aria-hidden", "true");
        mark.innerHTML = LOGO;
        dot.replaceWith(mark);
      }
    }
  }

  // The header's last button that shows (its menu; narrow and wide layouts
  // each have one, and the other is hidden).
  function lastShown(header) {
    var buttons = header ? header.querySelectorAll("button:not(.yk-theme)") : [];
    for (var i = buttons.length - 1; i >= 0; i--) {
      if (buttons[i].getClientRects().length) return buttons[i];
    }
    return null;
  }

  // The switch sits in the header before its menu button; a page without a
  // header gets it in the corner.
  function switcher() {
    var existing = document.querySelector(".yk-theme");
    if (existing && (existing.classList.contains("yk-corner") || existing.getClientRects().length)) return;
    // Its spot was hidden when the layout changed: placed again.
    if (existing) existing.remove();
    var button = document.createElement("button");
    button.type = "button";
    button.className = "yk-theme";
    button.innerHTML = ICONS;
    button.addEventListener("click", cycle);
    var last = lastShown(document.querySelector("header"));
    if (last && last.parentNode) {
      last.parentNode.insertBefore(button, last);
    } else {
      button.classList.add("yk-corner");
      document.body.appendChild(button);
    }
    apply(choice());
  }

  // FreeLLMAPI's paid service is not part of the product: its page and the
  // links to it go, and the page itself leads home.
  function premium() {
    if (/^\/premium\/?$/.test(shownPath())) {
      window.history.replaceState(null, "", "/");
      window.dispatchEvent(new PopStateEvent("popstate"));
    }
    var links = document.querySelectorAll("a[href]");
    for (var i = 0; i < links.length; i++) {
      var href = links[i].getAttribute("href") || "";
      if (/(^|\/)premium\/?$/.test(href) || /freellmapi\.co\b/.test(href)) {
        var item = links[i].closest("li") || links[i];
        item.style.display = "none";
      }
    }
  }

  // Its setup commands run FreeLLMAPI's own package: the product sets up
  // these tools itself (Connect on the Intelligence page's Agents tab), so
  // their cards say so. The other tools keep the address and key to enter.
  var CONNECTS = ["Claude Code", "Codex CLI", "OpenCode", "Aider"];
  function setup() {
    var blocks = document.querySelectorAll("pre, code");
    for (var i = 0; i < blocks.length; i++) {
      var block = blocks[i];
      if (!/^\s*npx\s+freellmapi\b/.test(block.textContent || "")) continue;
      var box = block.closest("pre") || block.parentElement || block;
      if (box.dataset.ykSetup) continue;
      box.dataset.ykSetup = "1";
      box.style.display = "none";
      var card = box.closest('[data-slot="card"]');
      var tools = card ? CONNECTS.filter(function (name) { return card.textContent.indexOf(name) >= 0; }) : CONNECTS;
      if (card && !tools.length) {
        if (box.parentElement !== card && box.parentElement.dataset.slot !== "card-content") box.parentElement.style.display = "none";
        continue;
      }
      var note = document.createElement("p");
      note.className = "yk-setup";
      note.textContent = "In " + PRODUCT + ", open Intelligence, then Agents, and press Connect next to "
        + (card ? tools[0] : "a tool") + ".";
      box.parentNode.insertBefore(note, box);
    }
  }

  // The assistant's face (the app's hask: the logo's tile with eyes and a
  // smile) over the empty chat. Its gradient follows the time of day like
  // the app's; it blinks, glances and breathes (CSS, still with reduced
  // motion).
  var TIMES = [
    [5, 8, "#8a6bff", "#ff9e7a"],
    [8, 17, "#6d6bff", "#22c3dc"],
    [17, 20, "#7a5cff", "#ff7ab0"],
  ];
  function face() {
    var hour = new Date().getHours();
    var top = "#3f3db0", foot = "#1b8fb5";
    for (var i = 0; i < TIMES.length; i++) {
      if (hour >= TIMES[i][0] && hour < TIMES[i][1]) { top = TIMES[i][2]; foot = TIMES[i][3]; }
    }
    return '<svg viewBox="0 0 100 100" aria-hidden="true" focusable="false">'
      + '<defs><linearGradient id="yk-hask" x1="0" y1="0" x2="1" y2="1">'
      + '<stop offset="0" stop-color="' + top + '"/><stop offset="1" stop-color="' + foot + '"/>'
      + '</linearGradient></defs><g class="yk-breath">'
      + '<path d="M17 6H59A35 35 0 0 1 94 41V83A11 11 0 0 1 83 94H17A11 11 0 0 1 6 83V17A11 11 0 0 1 17 6Z" fill="url(#yk-hask)"/>'
      + '<g class="yk-look"><g class="yk-eyes" fill="#fff">'
      + '<rect x="30" y="37" width="14" height="14" rx="7"/><rect x="56" y="37" width="14" height="14" rx="7"/>'
      + '</g><path d="M43 60Q50 64 57 60" fill="none" stroke="#fff" stroke-width="5" stroke-linecap="round"/>'
      + '</g></g></svg>';
  }
  // The greeting for the hour, with the same parts of the day as the app's
  // Welcome page (5-12 morning, 12-18 afternoon, then evening).
  function greeting() {
    var hour = new Date().getHours();
    return hour >= 5 && hour < 12 ? "Good morning"
      : hour >= 12 && hour < 18 ? "Good afternoon"
      : hour >= 18 && hour < 23 ? "Good evening" : "Hello, night owl";
  }
  function avatar() {
    if (!/^\/playground\/?$/.test(shownPath())) return;
    var titles = document.querySelectorAll("div.space-y-2.max-w-sm > p.text-base.font-medium");
    for (var i = 0; i < titles.length; i++) {
      var box = titles[i].parentNode;
      var hello = box.querySelector(".yk-greet");
      if (hello) {
        if (hello.textContent !== greeting()) hello.textContent = greeting();
        continue;
      }
      var mark = document.createElement("div");
      mark.className = "yk-hask";
      mark.innerHTML = face();
      hello = document.createElement("p");
      hello.className = "yk-greet";
      hello.textContent = greeting();
      box.insertBefore(mark, titles[i]);
      box.insertBefore(hello, titles[i]);
    }
  }

  // The Routing page: keys for other devices on the network, with their
  // limits, ends and usage, and the switch that shares haskone AI there.
  // It talks to the sharing gateway on this PC (haskone_core::share),
  // which answers only this PC and the dashboard's own pages.
  var SHARE_API = "http://127.0.0.1:" + SHARE_PORT + "/haskone/share";
  var sharedState = null;
  var sharedError = "";
  var madeKey = null;
  var sharedTimer = 0;

  function el(tag, props, children) {
    var node = document.createElement(tag);
    if (props) for (var name in props) {
      if (name === "text") node.textContent = props[name];
      else if (name === "on") for (var ev in props.on) node.addEventListener(ev, props.on[ev]);
      else node.setAttribute(name, props[name]);
    }
    (children || []).forEach(function (c) { if (c) node.append(c); });
    return node;
  }
  function count(n) { return Number(n || 0).toLocaleString(); }
  function stamp(seconds) {
    return seconds ? new Date(seconds * 1000).toLocaleString(undefined, { dateStyle: "medium", timeStyle: "short" }) : "—";
  }
  function ago(seconds) {
    if (!seconds) return "Never used";
    var s = Math.max(0, Date.now() / 1000 - seconds);
    if (s < 60) return "Just now";
    if (s < 3600) return Math.floor(s / 60) + " min ago";
    if (s < 86400) return Math.floor(s / 3600) + " h ago";
    return Math.floor(s / 86400) + " d ago";
  }

  function shareCall(method, path, body) {
    return fetch(SHARE_API + path, {
      method: method,
      headers: body ? { "Content-Type": "application/json" } : undefined,
      body: body ? JSON.stringify(body) : undefined,
    }).then(function (answer) {
      return answer.json().catch(function () { return {}; }).then(function (data) {
        if (!answer.ok) throw new Error(data.error && data.error.message || "The request failed (" + answer.status + ").");
        return data;
      });
    }, function () {
      throw new Error("The sharing service does not answer. Stop and start the local server in " + PRODUCT + ", then try again.");
    });
  }

  function loadShared() {
    return shareCall("GET", "").then(function (data) {
      sharedState = data; sharedError = "";
    }, function (e) { sharedError = e.message; }).then(function () { drawShared(); drawHome(); });
  }

  function meterRow(label, used, most) {
    var share = most ? Math.min(1, used / most) : 0;
    return el("div", { class: "yk-meter-row" }, [
      el("div", { class: "yk-meter-text" }, [
        el("span", { text: label }),
        el("span", { text: count(used) + (most ? " / " + count(most) : "") }),
      ]),
      most ? el("div", { class: "yk-meter" }, [
        el("i", { class: share >= 1 ? "full" : "", style: "width:" + (share * 100).toFixed(1) + "%" }),
      ]) : null,
    ]);
  }

  function guestText(key, entry) {
    var lines = [AI + " on this network, from " + PRODUCT + ".", ""];
    if (sharedState && sharedState.address) {
      lines.push("Open: " + sharedState.address + "/#key=" + key, "");
      lines.push("Or in your own apps (OpenAI-compatible):", "Address: " + sharedState.api, "Key: " + key);
    } else {
      lines.push("Key: " + key);
    }
    if (entry.expires) lines.push("", "Works until " + stamp(entry.expires) + ".");
    return lines.join("\n");
  }

  function copyButton(label, text) {
    var button = el("button", { type: "button", class: "yk-btn quiet", text: label });
    button.addEventListener("click", function () {
      navigator.clipboard.writeText(text).then(function () {
        button.textContent = "Copied";
        setTimeout(function () { button.textContent = label; }, 1500);
      });
    });
    return button;
  }

  function sharingCard() {
    var s = sharedState;
    var busyNote = el("p", { class: "yk-note", text: "" });
    var toggle = el("button", { type: "button", class: "yk-btn" + (s.on ? " quiet" : ""), text: s.on ? "Stop sharing" : "Share on this network" });
    toggle.addEventListener("click", function () {
      toggle.disabled = true;
      if (!s.on && !s.firewall) busyNote.textContent = "Windows is asking for administrator approval…";
      shareCall("POST", s.on ? "/off" : "/on").then(function (data) {
        sharedState = data; sharedError = "";
      }, function (e) { sharedError = e.message; }).then(drawShared);
    });
    return el("section", { class: "yk-card" }, [
      el("div", { class: "yk-card-head" }, [
        el("div", {}, [
          el("h2", { text: s.on ? "Shared on this network" : "Not shared" }),
          el("p", { class: "yk-note", text: s.on
            ? "Devices on your private network can use " + AI + " and the apps you share, with a key from below."
            : "Only this computer can use " + AI + " and your apps now." }),
        ]),
        toggle,
      ]),
      s.address ? el("div", { class: "yk-address" }, [
        el("div", {}, [el("span", { class: "yk-label", text: "Page for devices" }), el("code", { text: s.address })]),
        el("div", {}, [el("span", { class: "yk-label", text: "Address for AI apps" }), el("code", { text: s.api })]),
      ]) : el("p", { class: "yk-note", text: "This PC is not on a private network, so there is nothing to share on." }),
      !s.firewall && !s.on ? el("p", { class: "yk-note", text:
        "The first time, Windows asks for administrator approval to let devices on private networks reach "
        + PRODUCT + " on port " + s.port + ". Public networks stay closed." }) : null,
      busyNote,
    ]);
  }

  // The builds of the local server, each with its switch. A shared one has a
  // port of its own on the network.
  function appsCard() {
    var s = sharedState, apps = s.apps || [];
    var note = el("p", { class: "yk-note", role: "status", text: "" });
    var rows = apps.map(function (app) {
      var button = el("button", { type: "button", class: "yk-btn small" + (app.shared ? " quiet" : ""), text: app.shared ? "Stop sharing" : "Share" });
      button.addEventListener("click", function () {
        button.disabled = true;
        if (!app.shared && s.on && !s.appsFirewall) note.textContent = "Windows is asking for administrator approval…";
        shareCall("POST", "/apps/" + app.name + (app.shared ? "/unshare" : "/share")).then(function (data) {
          sharedState = data; sharedError = "";
        }, function (e) { sharedError = e.message; }).then(drawShared);
      });
      var state = !app.shared ? "Only here" : s.on ? "Shared" : "When sharing is on";
      return el("tr", {}, [
        el("td", {}, [el("div", { class: "yk-name", text: app.name })]),
        el("td", {}, [el("span", { class: "yk-pill " + (app.shared && s.on ? "on" : "off"), text: state })]),
        el("td", {}, [app.shared && app.address ? el("code", { text: app.address }) : null]),
        el("td", { class: "yk-row-actions" }, [button]),
      ]);
    });
    return el("section", { class: "yk-card" }, [
      el("h2", { text: "Apps" }),
      el("p", { class: "yk-note", text: "Your builds from the local server. A shared one shows on the page of everyone with a key, and opens at an address of its own. Database tools are never shared." }),
      rows.length
        ? el("div", { class: "yk-table-wrap" }, [el("table", { class: "yk-table" }, [el("tbody", {}, rows)])])
        : el("p", { class: "yk-note", text: "No builds yet. Make one on the Localhost page in " + PRODUCT + "." }),
      !s.appsFirewall && apps.length ? el("p", { class: "yk-note", text: "The first shared app makes Windows ask once more for administrator approval: each app needs a port, from 31420 to 31439, on private networks only." }) : null,
      note,
    ]);
  }

  function newKeyCard() {
    var name = el("input", { placeholder: "Room 12, Front desk, Alex's laptop…", maxlength: "60", "aria-label": "Name" });
    var days = el("select", { "aria-label": "Ends" }, [
      ["0", "Never"], ["1", "In 1 day"], ["3", "In 3 days"], ["7", "In 7 days"], ["30", "In 30 days"], ["90", "In 90 days"],
    ].map(function (o) { return el("option", { value: o[0], text: o[1] }); }));
    var requests = el("input", { type: "number", min: "0", placeholder: "No limit", "aria-label": "Requests a day" });
    var tokens = el("input", { type: "number", min: "0", step: "1000", placeholder: "No limit", "aria-label": "Tokens a day" });
    var make = el("button", { type: "submit", class: "yk-btn", text: "Make key" });
    var form = el("form", { class: "yk-form" }, [
      el("label", {}, [el("span", { class: "yk-label", text: "Name" }), name]),
      el("label", {}, [el("span", { class: "yk-label", text: "Ends" }), days]),
      el("label", {}, [el("span", { class: "yk-label", text: "Requests a day" }), requests]),
      el("label", {}, [el("span", { class: "yk-label", text: "Tokens a day" }), tokens]),
      make,
    ]);
    form.addEventListener("submit", function (event) {
      event.preventDefault();
      make.disabled = true;
      var number = function (input) { var n = parseInt(input.value, 10); return n > 0 ? n : null; };
      shareCall("POST", "/keys", {
        name: name.value, days: parseInt(days.value, 10) || null,
        requestsPerDay: number(requests), tokensPerDay: number(tokens),
      }).then(function (data) {
        madeKey = data;
        return loadShared();
      }, function (e) { sharedError = e.message; drawShared(); });
    });
    var children = [
      el("h2", { text: "New key" }),
      el("p", { class: "yk-note", text: "One key per person, room or device: each has its own limits and can be turned off on its own." }),
      form,
    ];
    if (madeKey) {
      children.push(el("div", { class: "yk-made" }, [
        el("p", { text: "The key for “" + madeKey.entry.name + "”. It is shown only now: copy it before you leave this page." }),
        el("code", { text: madeKey.key }),
        el("div", { class: "yk-actions" }, [
          copyButton("Copy key", madeKey.key),
          copyButton("Copy for a guest", guestText(madeKey.key, madeKey.entry)),
          el("button", { type: "button", class: "yk-btn quiet", text: "Done", on: { click: function () { madeKey = null; drawShared(); } } }),
        ]),
      ]));
    }
    return el("section", { class: "yk-card" }, children);
  }

  function keyRow(k) {
    var ended = k.expires && k.expires * 1000 <= Date.now();
    var state = k.revoked ? "Off" : ended ? "Ended" : "On";
    var toggle = el("button", { type: "button", class: "yk-btn quiet small", text: k.revoked ? "Turn on" : "Turn off" });
    toggle.addEventListener("click", function () {
      shareCall("POST", "/keys/" + k.id + (k.revoked ? "/restore" : "/revoke")).then(function (data) {
        sharedState = data;
      }, function (e) { sharedError = e.message; }).then(drawShared);
    });
    var remove = el("button", { type: "button", class: "yk-btn quiet small danger", text: "Delete" });
    remove.addEventListener("click", function () {
      if (!window.confirm("Delete the key “" + k.name + "”? Devices that use it stop working.")) return;
      shareCall("DELETE", "/keys/" + k.id).then(function (data) {
        sharedState = data;
      }, function (e) { sharedError = e.message; }).then(drawShared);
    });
    var where = k.usage.lastAddress ? " · " + k.usage.lastAddress : "";
    return el("tr", {}, [
      el("td", {}, [
        el("div", { class: "yk-name", text: k.name }),
        el("div", { class: "yk-sub", text: "…" + k.ends + " · made " + stamp(k.made) }),
      ]),
      el("td", {}, [el("span", { class: "yk-pill " + state.toLowerCase(), text: state })]),
      el("td", { class: "yk-today" }, [
        meterRow("Requests", k.usage.requestsToday, k.requestsPerDay),
        meterRow("Tokens", k.usage.tokensToday, k.tokensPerDay),
      ]),
      el("td", {}, [
        el("div", { text: count(k.usage.requests) + " requests" }),
        el("div", { class: "yk-sub", text: count(k.usage.tokens) + " tokens" }),
      ]),
      el("td", {}, [
        el("div", { text: ago(k.usage.lastSeen) }),
        el("div", { class: "yk-sub", text: (k.usage.addresses || []).length > 1
          ? k.usage.addresses.length + " devices" + where : where.replace(" · ", "") }),
      ]),
      el("td", { text: k.expires ? stamp(k.expires) : "Never" }),
      el("td", { class: "yk-row-actions" }, [toggle, remove]),
    ]);
  }

  function keysCard() {
    var keys = sharedState.keys || [];
    var body = keys.length
      ? el("div", { class: "yk-table-wrap" }, [el("table", { class: "yk-table" }, [
          el("thead", {}, [el("tr", {}, ["Name", "State", "Today", "In all", "Last used", "Ends", ""].map(function (h) {
            return el("th", { text: h });
          }))]),
          el("tbody", {}, keys.map(keyRow)),
        ])])
      : el("p", { class: "yk-note", text: "No keys yet. Make one above for each person or device." });
    return el("section", { class: "yk-card" }, [el("h2", { text: "Keys" }), body]);
  }

  function drawShared() {
    var page = document.querySelector(".yk-shared");
    if (!page) return;
    var children = [
      tabStrip(ROUTING_TABS),
      hero("Routing", "Let people and devices on your network use " + AI
        + " and the apps you run, each with a key of their own, daily limits and an end date. Your own key never leaves this computer."),
    ];
    if (sharedError) children.push(el("p", { class: "yk-error", role: "alert", text: sharedError }));
    if (sharedState) children.push(sharingCard(), appsCard(), newKeyCard(), keysCard());
    page.replaceChildren.apply(page, children);
  }

  // The menu: Dashboard, Models, the assistant and Routing. Keys, which reach
  // the models, are a tab of Models; Agents, which use them, one of Routing.
  function pageLink(path, text, className) {
    var link = el("a", { href: path, text: text, class: className || "" });
    link.addEventListener("click", function (event) {
      if (event.ctrlKey || event.metaKey || event.shiftKey) return;
      event.preventDefault();
      go(path);
    });
    return link;
  }
  function at(path) { return shownPath().replace(/\/$/, "").indexOf(path) === 0; }
  function menu(header) {
    var hask = header.querySelector('nav a[href="/playground"]');
    if (!hask) return;
    var link = header.querySelector("a.yk-shared-link");
    if (!link) {
      link = pageLink(ROUTING_PATH, "Routing");
      hask.after(link);
    }
    var here = at(ROUTING_PATH) || at("/agents");
    var look = "yk-shared-link relative text-sm px-1 py-4 transition-colors "
      + (here ? "text-foreground after:absolute after:inset-x-0 after:-bottom-px after:h-px after:bg-foreground"
        : "text-muted-foreground hover:text-foreground");
    if (link.className !== look) link.className = look;
    ["/keys", "/agents"].forEach(function (path) {
      var own = header.querySelector('nav a[href="' + path + '"]');
      if (own && own.style.display !== "none") own.style.display = "none";
    });
    var models = header.querySelector('nav a[href="/models"]');
    if (models) models.classList.toggle("yk-here", at("/keys"));
  }

  var ROUTING_TABS = [[ROUTING_PATH, "Your network"], ["/agents", "Agents"]];
  var MODEL_TABS = [["/models/chat", "Chat models"], ["/models/image", "Image"], ["/models/video", "Video"],
    ["/models/audio", "Audio"], ["/models/embeddings", "Embeddings"], ["/models/decision", "Decision"],
    ["/models/search", "Search"], ["/models/fusion", "Fusion"], ["/keys", "Keys"]];
  function tabStrip(tabs) {
    return el("nav", { class: "yk-picks yk-tabs", "aria-label": "Pages" }, tabs.map(function (tab) {
      var link = pageLink(tab[0], tab[1]);
      if (at(tab[0])) link.setAttribute("aria-current", "page");
      return link;
    }));
  }
  function tabs() {
    var main = document.querySelector("main");
    var strip = document.querySelector("main > .yk-tabs");
    var wanted = at("/keys") ? MODEL_TABS : at("/agents") ? ROUTING_TABS : null;
    var id = wanted ? wanted[0][0] : "";
    if (strip && strip.dataset.of !== id) { strip.remove(); strip = null; }
    if (main && wanted && !strip) {
      strip = tabStrip(wanted);
      strip.dataset.of = id;
      main.prepend(strip);
    }
    // The dashboard's own row of model kinds, and its menu, get Keys too.
    var last = document.querySelectorAll('main a[href="/models/fusion"]:not(.yk-tabs a), [role="menu"] a[href="/models/fusion"]');
    for (var i = 0; i < last.length; i++) {
      var row = last[i].parentElement;
      if (row.querySelector(".yk-keys")) continue;
      row.append(pageLink("/keys", "Keys", "yk-keys " + (last[i].hasAttribute("aria-current")
        ? row.firstElementChild.className : last[i].className)));
    }
  }

  // The assistant is one of the agents: the first, and ready as it is.
  function agents() {
    if (!at("/agents")) return;
    var card = document.querySelector('main [data-slot="card"]');
    var grid = card && card.parentElement;
    if (!grid || grid.querySelector(".yk-agent")) return;
    var mark = el("div", { class: "yk-hask" });
    mark.innerHTML = face();
    grid.prepend(el("section", { class: "yk-card yk-agent" }, [
      el("div", { class: "yk-card-head" }, [mark, el("span", { class: "yk-pill on", text: "Built in" })]),
      el("h2", { text: AI }),
      el("p", { class: "yk-note", text: PRODUCT + "'s own assistant. It uses the models and keys you have here, so there is nothing to set up." }),
      el("div", { class: "yk-actions" }, [
        goButton("Open " + AI, "/playground"),
        goButton("Share it", ROUTING_PATH, true),
      ]),
    ]));
  }

  // The logos of models and services (haskone_core::ai_logos), each in its
  // brand's colour, made lighter or darker where the card would hide it.
  function light(rgb) {
    var c = rgb.map(function (v) { v /= 255; return v <= 0.03928 ? v / 12.92 : Math.pow((v + 0.055) / 1.055, 2.4); });
    return 0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2];
  }
  function legible(color, onDark) {
    var card = light(onDark ? [43, 43, 43] : [251, 251, 251]);
    var rgb = [color >> 16, (color >> 8) & 255, color & 255];
    for (var i = 0; i < 40; i++) {
      var own = light(rgb);
      if ((Math.max(own, card) + 0.05) / (Math.min(own, card) + 0.05) >= 3) break;
      rgb = rgb.map(function (v) { return onDark ? v + (255 - v) * 0.08 : v * 0.92; });
    }
    return "rgb(" + rgb.map(Math.round).join(",") + ")";
  }
  // As model_names::family tells them.
  function familyLogo(name) {
    var words = String(name || "").toLowerCase().split("/").pop().split(/[-_ :]+/);
    for (var i = 0; i < words.length; i++) {
      if (/^distill/.test(words[i + 1] || "")) continue;
      for (var j = 0; j < FAMILIES.length; j++) {
        var start = FAMILIES[j][0];
        if (words[i].indexOf(start) !== 0) continue;
        var rest = words[i].slice(start.length);
        if (!rest || /^[\d.]/.test(rest) || start.length > 4) return FAMILIES[j][1];
      }
    }
    return null;
  }
  function serviceLogo(name) {
    name = String(name || "").toLowerCase();
    if (/openai(?!-compatible)/.test(name)) return "openai";
    for (var i = 0; i < SERVICES.length; i++) if (name.indexOf(SERVICES[i][0]) >= 0) return SERVICES[i][1];
    return null;
  }
  // A tile with `logo` before `place`, drawn again only when it changes.
  function tile(place, logo) {
    var old = place.previousElementSibling;
    if (!old || !old.classList.contains("yk-mark")) {
      old = el("span", { class: "yk-mark", "aria-hidden": "true" });
      place.before(old);
    }
    var id = logo && LOGOS[logo] ? logo : "none";
    if (old.dataset.logo === id) return;
    old.dataset.logo = id;
    var found = LOGOS[id];
    old.innerHTML = found ? found[0]
      : '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.6"><rect x="6" y="6" width="12" height="12" rx="2"/><path d="M9 2v4M15 2v4M9 18v4M15 18v4M2 9h4M2 15h4M18 9h4M18 15h4"/></svg>';
    old.style.setProperty("--yk-light", found ? legible(found[1], false) : "currentColor");
    old.style.setProperty("--yk-dark", found ? legible(found[1], true) : "currentColor");
  }
  function marks() {
    if (at("/models")) {
      var links = document.querySelectorAll('main tbody a[href^="/models/"]');
      for (var i = 0; i < links.length; i++) {
        var id = links[i].getAttribute("href").split("/").pop();
        try { id = decodeURIComponent(id); } catch (e) {}
        var name = links[i].querySelector(".font-medium");
        name = name ? name.textContent : links[i].textContent;
        tile(links[i], familyLogo(id) || familyLogo(name) || serviceLogo(served[name]));
      }
    } else if (at("/keys")) {
      var titles = document.querySelectorAll("main button > h3");
      for (var j = 0; j < titles.length; j++) tile(titles[j], serviceLogo(titles[j].textContent));
    }
  }

  function shared() {
    var header = document.querySelector("header");
    if (header) menu(header);
    var main = document.querySelector("main");
    var page = document.querySelector(".yk-shared");
    var here = shownPath() === ROUTING_PATH;
    if (!here) {
      if (page) {
        page.remove();
        if (main) for (var i = 0; i < main.children.length; i++) main.children[i].style.display = "";
        clearInterval(sharedTimer);
        sharedTimer = 0;
        madeKey = null;
      }
      return;
    }
    if (!main) return;
    // The dashboard draws its page for unknown addresses: hidden under ours.
    for (var j = 0; j < main.children.length; j++) {
      if (!main.children[j].classList.contains("yk-shared")) main.children[j].style.display = "none";
    }
    if (!page) {
      page = el("div", { class: "yk-shared" });
      main.append(page);
      drawShared();
      loadShared();
      sharedTimer = setInterval(function () {
        if (!document.hidden && !madeKey && !document.activeElement.closest(".yk-form")) loadShared();
      }, 5000);
      document.title = "Routing · " + NAME;
    }
  }

  // The top of a page of the product's own: the assistant's face, the
  // greeting for the hour, the title and what the page is for.
  function hero(title, about, more) {
    var mark = el("div", { class: "yk-hask" });
    mark.innerHTML = face();
    return el("header", { class: "yk-hero" }, [
      mark,
      el("div", { class: "yk-hero-text" }, [
        el("p", { class: "yk-greet", text: greeting() }),
        el("h1", { text: title }),
        el("p", { class: "yk-note lead", text: about }),
        more || null,
      ]),
    ]);
  }

  // The dashboard's own API, signed in like its pages.
  function api(path) {
    var token = null;
    try { token = localStorage.getItem("freellmapi_dashboard_token"); } catch (e) {}
    if (!token) return Promise.reject(new Error("Not signed in."));
    return fetched.call(window, path, { headers: { Authorization: "Bearer " + token } }).then(function (answer) {
      if (!answer.ok) throw new Error("The request failed (" + answer.status + ").");
      return answer.json();
    });
  }

  // Cloud, local, free and paid models. A model several providers serve is
  // one row, in every choice one of them is in.
  var PICKS = [["all", "All"], ["cloud", "Cloud"], ["local", "Local"], ["free", "Free"], ["paid", "Paid"]];
  var PICK_KEY = "haskone-model-pick";
  var chat = null;
  // The first service of each model, for one whose family has no logo.
  var served = {};
  function traits(row) {
    var own = row.platform === "custom";
    var local = own && /127\.0\.0\.1|localhost|\[::1\]/.test(row.endpointScope || "");
    var paid = own ? !local : PAID_ONLY.indexOf(row.platform) >= 0
      || (FREE_THEN_PAID.indexOf(row.platform) >= 0 && !/:free$/.test(row.modelId || ""));
    var free = own ? local : PAID_ONLY.indexOf(row.platform) < 0;
    return { all: true, cloud: !local, local: local, free: free, paid: paid };
  }
  function readChat(rows) {
    if (!Array.isArray(rows)) return;
    chat = {};
    rows.forEach(function (row) {
      if (!row.keyCount || row.retiredUpstream) return;
      var name = row.groupLabel || row.displayName || row.modelId;
      var known = chat[name] || (chat[name] = {});
      if (!served[name]) served[name] = row.platform;
      var is = traits(row);
      for (var key in is) if (is[key]) known[key] = true;
    });
  }
  function counted(pick) {
    var n = 0;
    for (var name in chat || {}) if (chat[name][pick]) n++;
    return n;
  }
  var chatAsked = 0;
  function askChat() {
    if (Date.now() - chatAsked < 15000) return;
    chatAsked = Date.now();
    api("/api/fallback").then(function (rows) { readChat(rows); drawHome(); schedule(); }, function () { chatAsked = Date.now() - 12000; });
  }
  function picked() {
    var stored = null;
    try { stored = sessionStorage.getItem(PICK_KEY); } catch (e) {}
    return PICKS.some(function (p) { return p[0] === stored; }) ? stored : "all";
  }
  function setPick(pick) {
    try { sessionStorage.setItem(PICK_KEY, pick); } catch (e) {}
    schedule();
  }
  function modelPicks() {
    var bar = document.querySelector(".yk-picks:not(.yk-tabs)");
    var table = /^\/models\/chat\/?$/.test(shownPath()) && document.querySelector("main table");
    if (!table) {
      if (bar) bar.remove();
      return;
    }
    askChat();
    var frame = table.parentElement;
    if (!bar) {
      bar = el("div", { class: "yk-picks", role: "group", "aria-label": "Which models" }, PICKS.map(function (p) {
        return el("button", { type: "button", "data-pick": p[0], on: { click: function () { setPick(p[0]); } } }, [
          el("span", { text: p[1] }), el("b", { text: "" }),
        ]);
      }));
    }
    if (bar.nextElementSibling !== frame) frame.before(bar);
    var pick = picked();
    for (var i = 0; i < bar.children.length; i++) {
      var button = bar.children[i], id = button.dataset.pick;
      button.setAttribute("aria-pressed", String(id === pick));
      var number = chat ? count(counted(id)) : "";
      if (button.lastChild.textContent !== number) button.lastChild.textContent = number;
    }
    var rows = table.querySelectorAll("tbody > tr");
    var shown = 0;
    for (var j = 0; j < rows.length; j++) {
      var name = rows[j].querySelector('a[href^="/models/chat/"] .font-medium');
      var is = name && chat && chat[name.textContent];
      var hide = pick !== "all" && !!chat && !(is && is[pick]);
      if (rows[j].hidden !== hide) rows[j].hidden = hide;
      if (!hide) shown++;
    }
    // "Enable all" and "Disable all" reach every model the dashboard lists,
    // also those hidden here, so they go while a choice hides some.
    document.documentElement.classList.toggle("yk-picked", pick !== "all");
    var none = frame.parentElement.querySelector(".yk-none");
    var text = pick === "local"
      ? "No local model is ready. Get one in " + PRODUCT + ": Intelligence, Models, Local."
      : "No model here matches this choice.";
    if (shown || pick === "all" || !chat) { if (none) none.remove(); }
    else if (!none) frame.after(el("p", { class: "yk-note yk-none", text: text }));
    else if (none.textContent !== text) none.textContent = text;
  }

  // The dashboard's top: hello, where to go, and how the models, the
  // address for apps and the sharing stand. Its figures follow below.
  var appKey = null;
  function goButton(label, path, quiet) {
    return el("button", { type: "button", class: "yk-btn" + (quiet ? " quiet" : ""), text: label, on: { click: function () { go(path); } } });
  }
  function homeCard(title, children) {
    return el("section", { class: "yk-card" }, [el("h2", { text: title })].concat(children));
  }
  function drawHome() {
    var home = document.querySelector(".yk-home");
    if (!home) return;
    var ready = chat ? counted("all") : 0;
    var about = !chat ? "Your AI, cloud and local, behind one address."
      : ready ? count(ready) + (ready === 1 ? " model is" : " models are") + " ready, behind one address."
      : "No model is ready yet. Add a key, or get a local model in " + PRODUCT + ".";
    var address = window.location.origin + "/v1";
    var on = sharedState && sharedState.on;
    var keys = sharedState ? (sharedState.keys || []).filter(function (k) {
      return !k.revoked && !(k.expires && k.expires * 1000 <= Date.now());
    }) : [];
    var today = keys.reduce(function (sum, k) { return sum + (k.usage.requestsToday || 0); }, 0);
    home.replaceChildren(
      hero(NAME, about, el("div", { class: "yk-actions" }, [
        goButton(AI, "/playground"),
        goButton("Add a key", "/keys", true),
        goButton("Share on your network", ROUTING_PATH, true),
      ])),
      el("div", { class: "yk-home-cards" }, [
        homeCard("Models", [
          el("div", { class: "yk-chips" }, PICKS.slice(1).map(function (p) {
            return el("button", { type: "button", on: { click: function () { setPick(p[0]); go("/models/chat"); } } }, [
              el("b", { text: chat ? count(counted(p[0])) : "–" }), el("span", { text: p[1] }),
            ]);
          })),
        ]),
        homeCard("For your apps", [
          el("code", { text: address }),
          el("div", { class: "yk-actions" }, [
            copyButton("Copy address", address),
            appKey ? copyButton("Copy key", appKey) : null,
          ]),
        ]),
        homeCard("Routing", [
          el("div", { class: "yk-state" }, [
            el("span", { class: "yk-pill " + (on ? "on" : "off"), text: !sharedState ? "Not available" : on ? "Shared" : "Not shared" }),
            sharedState ? el("span", { class: "yk-note", text: count(keys.length) + (keys.length === 1 ? " key" : " keys")
              + " · " + count(today) + (today === 1 ? " request today" : " requests today") }) : null,
          ]),
          on && sharedState.address ? el("code", { text: sharedState.address }) : null,
          el("div", { class: "yk-actions" }, [goButton("Manage", ROUTING_PATH, true)]),
        ]),
      ])
    );
  }
  function home() {
    var nav = document.querySelector('header nav a[href="' + HOME_PATH + '"]');
    // First in the menu, like the app's Welcome.
    var item = nav && (nav.parentElement.tagName === "NAV" ? nav : nav.parentElement);
    if (item && item.style.order !== "-1") item.style.order = "-1";
    var top = document.querySelector(".yk-home");
    var figures = shownPath() === HOME_PATH && document.querySelector(".analytics-viz");
    if (!figures) {
      if (top) top.remove();
      return;
    }
    if (!top) {
      top = el("div", { class: "yk-home" });
      figures.before(top);
      drawHome();
      askChat();
      loadShared();
      if (!appKey) api("/api/settings/api-key").then(function (told) { appKey = told.apiKey || null; drawHome(); }, function () {});
    }
  }
  window.addEventListener("popstate", function () { schedule(); });

  var queued = false;
  function update() {
    queued = false;
    if (!document.body) return;
    rename(document.body);
    logo();
    premium();
    setup();
    avatar();
    shared();
    home();
    tabs();
    agents();
    modelPicks();
    marks();
    // A header drawn later replaces the corner switch.
    var corner = document.querySelector(".yk-theme.yk-corner");
    if (corner && lastShown(document.querySelector("header"))) corner.remove();
    switcher();
  }
  function schedule() {
    if (!queued) {
      queued = true;
      window.requestAnimationFrame(update);
    }
  }

  apply(choice());
  dark.addEventListener("change", function () { if (choice() === "system") apply("system"); });
  window.addEventListener("resize", schedule);
  new MutationObserver(schedule).observe(document.documentElement, {
    childList: true, subtree: true, characterData: true,
  });
  if (document.readyState === "loading") {
    document.addEventListener("DOMContentLoaded", schedule);
  } else {
    schedule();
  }
})();
