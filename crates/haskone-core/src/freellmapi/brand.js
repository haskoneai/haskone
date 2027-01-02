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
  // The product's own guide to this part, or nothing.
  var GUIDE = __GUIDE__;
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
  // The chat opens without its settings beside it, until they are opened.
  try {
    if (localStorage.getItem("playground.settingsOpen") === null) localStorage.setItem("playground.settingsOpen", "false");
  } catch (e) {}
  var routed = false;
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
      if (url == null) {
        // How the router marks the entry it starts on.
        routed = true;
        return native.call(window.history, state, title);
      }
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
  readdress(window.location.pathname === "/" ? renamed(HOME_PATH, 1, 0) : window.location.pathname === "/shared" ? ROUTING_PATH : renamed(window.location.pathname, 1, 0));
  // Its router asks the document for its window right before it reads the
  // address, and has read it by the end of that step: the address is the
  // dashboard's own for that moment only, before anything is drawn.
  Object.defineProperty(document, "defaultView", {
    configurable: true,
    get: function () {
      if (!routed) {
        readdress(shownPath());
        queueMicrotask(showOurs);
      }
      return window;
    }
  });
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
    [/\s*New engines reach Premium first and Free 30 days later\./g, ""],
    [/https:\/\/api\.freellmapi\.co\b/g, PRODUCT + "'s model list"],
    [/\bAuto \(fallback chain\)/g, "Automatic"],
    [/^No saved conversations yet\.$/, "Your chats appear here. They are saved on this PC."],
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
        if (value && /free\s?llm\s?api|free-model|fallback chain/i.test(value)) {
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

  // A page without the header (signing in) has the switch in the corner.
  function switcher() {
    var corner = document.querySelector(".yk-theme.yk-corner");
    if (document.querySelector("header .yk-theme")) {
      if (corner) corner.remove();
      return;
    }
    if (corner) return;
    var button = document.createElement("button");
    button.type = "button";
    button.className = "yk-theme yk-corner";
    button.innerHTML = ICONS;
    button.addEventListener("click", cycle);
    document.body.appendChild(button);
    apply(choice());
  }

  // Takes a part's texts and addresses out of the page. The elements stay,
  // unseen: the dashboard's own script still counts on finding them.
  function empty(part) {
    part.style.display = "none";
    var walker = document.createTreeWalker(part, NodeFilter.SHOW_TEXT, null), node;
    while ((node = walker.nextNode())) if (node.nodeValue) node.nodeValue = "";
    var links = part.matches("a[href]") ? [part] : part.querySelectorAll("a[href]");
    for (var i = 0; i < links.length; i++) links[i].removeAttribute("href");
  }

  // FreeLLMAPI's paid service is not part of the product, nor are its website
  // and repository: links to them go, and the service's page leads home.
  function premium() {
    if (/^\/premium\/?$/.test(shownPath())) {
      window.history.replaceState(null, "", "/");
      window.dispatchEvent(new PopStateEvent("popstate"));
    }
    var links = document.querySelectorAll("a[href]");
    for (var i = 0; i < links.length; i++) {
      var href = links[i].getAttribute("href") || "";
      if (/(^|\/)premium\/?$/.test(href) || /freellmapi(\.co\b|$|[/.#?])/i.test(href)) {
        empty(links[i].closest("li") || links[i]);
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
      empty(box);
      if (box.dataset.ykSetup) continue;
      box.dataset.ykSetup = "1";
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
  var faces = 0;
  function face() {
    var paint = "yk-hask-" + (++faces);
    var hour = new Date().getHours();
    var top = "#3f3db0", foot = "#1b8fb5";
    for (var i = 0; i < TIMES.length; i++) {
      if (hour >= TIMES[i][0] && hour < TIMES[i][1]) { top = TIMES[i][2]; foot = TIMES[i][3]; }
    }
    return '<svg viewBox="0 0 100 100" aria-hidden="true" focusable="false">'
      + '<defs><linearGradient id="' + paint + '" x1="0" y1="0" x2="1" y2="1">'
      + '<stop offset="0" stop-color="' + top + '"/><stop offset="1" stop-color="' + foot + '"/>'
      + '</linearGradient></defs><g class="yk-breath">'
      + '<path d="M17 6H59A35 35 0 0 1 94 41V83A11 11 0 0 1 83 94H17A11 11 0 0 1 6 83V17A11 11 0 0 1 17 6Z" fill="url(#' + paint + ')"/>'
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
  // The empty chat looks like the app's: the assistant's face, what it can
  // do, and four ways to start.
  var STARTS = [
    ["Explain an error", "Explain this error and how to fix it: ", "pulse"],
    ["Write some code", "Write a PHP function that ", "code"],
    ["Speed up a query", "Make this SQL query faster and explain why: ", "data"],
    ["Improve some text", "Improve this text and keep its meaning: ", "text"],
  ];
  function composer() { return document.querySelector('[data-testid="liquid-composer"]'); }
  function begin(text) {
    var box = composer() && composer().querySelector("textarea");
    if (!box) return;
    // The dashboard reads what is typed from the field's own events.
    Object.getOwnPropertyDescriptor(HTMLTextAreaElement.prototype, "value").set.call(box, text);
    box.dispatchEvent(new Event("input", { bubbles: true }));
    box.focus();
    box.setSelectionRange(text.length, text.length);
  }
  function chatPage() { return /^\/playground\/?$/.test(shownPath()); }
  function avatar() {
    if (!chatPage()) return;
    var titles = document.querySelectorAll("div.space-y-2.max-w-sm > p.text-base.font-medium");
    for (var i = 0; i < titles.length; i++) {
      var box = titles[i].parentNode;
      var hello = box.querySelector(".yk-hello");
      if (hello) {
        if (hello.textContent !== greeting()) hello.textContent = greeting();
        continue;
      }
      box.classList.add("yk-start");
      var mark = el("div", { class: "yk-hask" });
      mark.innerHTML = face();
      [
        mark,
        el("p", { class: "yk-hello", text: greeting() }),
        el("h1", { text: "What can I help with?" }),
        el("p", { class: "yk-note", text: NAME + " picks a model for each question, or choose one below." }),
        el("div", { class: "yk-starts" }, STARTS.map(function (start) {
          return el("button", { type: "button", on: { click: function () { begin(start[1]); } } }, [
            glyph(start[2]), el("span", { text: start[0] }),
          ]);
        })),
      ].forEach(function (part) { box.insertBefore(part, titles[i]); });
    }
  }

  // The model is chosen in the message box, as in the app. The list is the
  // dashboard's own, from its Settings, shown over our button.
  function modelButton() { return document.querySelector('main .border-s [data-slot="popover-trigger"]'); }
  var pickSeen = false;
  function chatBox() {
    var root = document.documentElement;
    if (root.classList.contains("yk-pick-here")) {
      if (document.querySelector('[data-slot="popover-content"]')) pickSeen = true;
      else if (pickSeen) { root.classList.remove("yk-pick-here"); pickSeen = false; }
    }
    var box = chatPage() && composer();
    var own = box && modelButton();
    if (!own) return;
    var pick = box.querySelector(".yk-model");
    if (!pick) {
      var logo = el("span", { class: "yk-logo", "aria-hidden": "true" });
      logo.innerHTML = LOGO;
      pick = el("button", { type: "button", class: "yk-model", "aria-label": "Model", "aria-haspopup": "dialog" }, [logo, el("span"), glyph("down")]);
      pick.addEventListener("click", function () {
        var trigger = modelButton();
        if (!trigger) return;
        var at = pick.getBoundingClientRect();
        root.style.setProperty("--yk-pick-left", Math.max(8, Math.min(at.left, window.innerWidth - 340)) + "px");
        root.style.setProperty("--yk-pick-bottom", (window.innerHeight - at.top + 6) + "px");
        pickSeen = false;
        root.classList.add("yk-pick-here");
        trigger.click();
      });
      box.append(pick);
      box.after(el("p", { class: "yk-chat-note", text: "Messages go to the provider that answers. Chats are saved on this PC." }));
    }
    var name = own.textContent.trim();
    if (pick.children[1].textContent !== name) pick.children[1].textContent = name;
  }

  // A search over the saved chats, as in the app (`ai_chats::find`): in the
  // titles and in what was said. The list stays the dashboard's own; the
  // chats without the words are hidden in it.
  var finding = { words: "", rows: null, hits: {}, read: {}, turn: 0 };
  function wordsOf(text) { return text.toLowerCase().split(/\s+/).filter(Boolean); }
  function hasAll(text, words) {
    var low = text.toLowerCase();
    return words.every(function (w) { return low.indexOf(w) >= 0; });
  }
  function aroundOf(text, words) {
    var low = text.toLowerCase();
    var at = Math.min.apply(null, words.map(function (w) { return low.indexOf(w); }));
    var from = Math.max(0, at - 24);
    var gap = from ? text.slice(from, at).search(/\s/) : -1;
    if (gap >= 0) from += gap + 1;
    return (from ? "…" : "") + text.slice(from, from + 140).replace(/\s+/g, " ").trim();
  }
  function hitOf(row, words) {
    var said = (finding.read[row.id] || {}).said || [];
    for (var i = 0; i < said.length; i++) {
      var text = said[i].isError ? "" : said[i].content;
      if (typeof text === "string" && text && hasAll(text, words)) return { at: i, of: said.length, around: aroundOf(text, words) };
    }
    return hasAll(row.title || "", words) ? { at: -1 } : null;
  }
  function findChats(text) {
    var turn = ++finding.turn;
    finding.words = text.trim();
    if (!finding.words) { finding.rows = null; finding.hits = {}; finding.read = {}; schedule(); return; }
    setTimeout(function () {
      if (turn !== finding.turn) return;
      api("/api/conversations").then(function (rows) {
        var late = rows.filter(function (r) { return (finding.read[r.id] || {}).updated !== r.updatedAt; });
        // One after the other, and no more once something else is typed.
        return late.reduce(function (before, row) {
          return before.then(function () {
            if (turn !== finding.turn) return;
            return api("/api/conversations/" + row.id).then(function (whole) {
              finding.read[row.id] = { updated: row.updatedAt, said: whole.messages || [] };
            }, function () {});
          });
        }, Promise.resolve()).then(function () {
          if (turn !== finding.turn) return;
          var words = wordsOf(finding.words);
          finding.hits = {};
          rows.forEach(function (row) { finding.hits[row.id] = hitOf(row, words); });
          finding.rows = rows;
          schedule();
        });
      }).catch(function () {});
    }, 250);
    schedule();
  }
  // Shows the message found once its chat is open: the chat itself scrolls
  // to its end first.
  function showFound(hit) {
    var tries = 0;
    (function look() {
      var said = document.querySelectorAll("main .max-w-3xl.space-y-4 > div");
      if (said.length > hit.of && said[hit.at]) {
        setTimeout(function () { said[hit.at].scrollIntoView({ block: "start" }); }, 500);
      } else if (++tries < 40) setTimeout(look, 100);
    })();
  }
  // Chats as files: the gateway on this PC writes and reads them
  // (haskone_core::chat_files).
  var chatsSay = "";
  var chatsWrong = false;
  var chatsBusy = false;
  var chatsNew = false;
  function sayChats(text, wrong) { chatsSay = text; chatsWrong = !!wrong; schedule(); }
  function chatsCall(path, options) {
    return fetch(SHARE_API + "/chats" + path, options).then(function (answer) {
      if (answer.ok) return answer;
      return answer.json().catch(function () { return {}; }).then(function (data) {
        throw new Error(data.error && data.error.message || "The request failed (" + answer.status + ").");
      });
    }, function () {
      throw new Error("Chats cannot be exported or imported now. Stop and start " + AI + " in " + PRODUCT + ", then try again.");
    });
  }
  function whileBusy(says, work) {
    if (chatsBusy) return;
    closePanel();
    chatsBusy = true;
    sayChats(says);
    work().catch(function (e) { sayChats(e.message, true); }).then(function () { chatsBusy = false; schedule(); });
  }
  function chatRows() { return [].slice.call(document.querySelectorAll("main .border-e .overflow-y-auto ul > li")); }
  function openChat() {
    return chatRows().findIndex(function (row) { return row.firstElementChild && row.firstElementChild.classList.contains("bg-muted"); });
  }
  function fileName(title, form) {
    var clean = (title || "").replace(/[\/\\:*?"<>|\x00-\x1f]+/g, " ").replace(/\s+/g, " ").trim().slice(0, 80).replace(/[. ]+$/, "");
    var now = new Date();
    var day = now.getFullYear() + "-" + ("0" + (now.getMonth() + 1)).slice(-2) + "-" + ("0" + now.getDate()).slice(-2);
    return (clean ? "hask - " + clean : "hask chats " + day) + "." + form;
  }
  function exportChats(all, form) {
    var at = openChat(), shown = chatRows().length;
    whileBusy("Exporting…", function () {
      var title = "";
      return (all ? Promise.resolve("") : api("/api/conversations").then(function (rows) {
        // The page's own list and the router's must be the same one.
        if (!rows[at] || rows.length !== shown) throw new Error("The list of chats has changed. Reload the page, then try again.");
        title = rows[at].title;
        return "&id=" + rows[at].id;
      })).then(function (id) { return chatsCall("?form=" + form + id); }).then(function (answer) { return answer.blob(); }).then(function (file) {
        var link = el("a", { href: URL.createObjectURL(file), download: fileName(title, form) });
        document.body.append(link);
        link.click();
        link.remove();
        setTimeout(function () { URL.revokeObjectURL(link.href); }, 60000);
        sayChats("");
      });
    });
  }
  function importChats(file) {
    whileBusy("Importing…", function () {
      // The gateway takes no larger request.
      if (file.size > 32 * 1024 * 1024) return Promise.reject(new Error("This file is larger than 32 MB. Import it on the hask page of the " + PRODUCT + " app instead."));
      return chatsCall("", { method: "POST", headers: { "Content-Type": "application/octet-stream" }, body: file }).then(function (answer) { return answer.json(); }).then(function (done) {
        chatsNew = chatsNew || done.new > 0;
        sayChats(["Chats imported: " + done.new + ".", done.known ? "Already saved: " + done.known + "." : "", done.refused ? "Could not be imported: " + done.refused + "." : ""].filter(Boolean).join(" "));
      });
    });
  }
  // A button by every answer goes on from there in a copy of the chat.
  var CHAT_ID = "playground.conversationId";
  function numbered(title, rows) {
    var base = title.trim().replace(/ \((?:[2-9]|[1-9]\d{1,2})\)$/, "").slice(0, 190).trim(), n = 2;
    while (rows.some(function (row) { return row.title === base + " (" + n + ")"; })) n++;
    return base + " (" + n + ")";
  }
  // The messages alone: an empty element, for scrolling, ends the list.
  function chatSaid() {
    return [].slice.call(document.querySelectorAll("main .max-w-3xl.space-y-4 > .justify-start, main .max-w-3xl.space-y-4 > .justify-end"));
  }
  function branchChat(button) {
    var shown = chatSaid();
    var at = shown.findIndex(function (row) { return row.contains(button); });
    var id = Number(localStorage.getItem(CHAT_ID));
    whileBusy("Copying the chat…", function () {
      if (!id || at < 0) return Promise.reject(new Error("This chat is not saved yet. Try again when its answer is complete."));
      return Promise.all([api("/api/conversations/" + id), api("/api/conversations")]).then(function (told) {
        var chat = told[0], answer = chat.messages[at];
        if (chat.messages.length !== shown.length || !answer || answer.role !== "assistant") {
          throw new Error("This chat is still being saved, or it changed elsewhere. Try again when its answer is complete, or reload the page.");
        }
        return api("/api/conversations", {
          title: numbered(chat.title || "Chat", told[1]),
          messages: chat.messages.slice(0, at + 1).filter(function (m) { return !m.isError; }),
          model: chat.model, systemPrompt: chat.systemPrompt,
        });
      }).then(function (made) {
        // The page opens the chat named here, and reads its list anew.
        localStorage.setItem(CHAT_ID, String(made.id));
        window.location.reload();
      });
    });
  }
  function chatBranch() {
    if (!chatPage()) return;
    var copies = document.querySelectorAll('main .max-w-3xl.space-y-4 button[aria-label="Copy reply"]');
    for (var i = 0; i < copies.length; i++) {
      var copy = copies[i];
      if (copy.parentNode.querySelector(".yk-branch")) continue;
      var button = el("button", { type: "button", class: copy.className + " yk-branch", "aria-label": "Continue in a copy", title: "Continue in a copy" }, [glyph("branch")]);
      button.addEventListener("click", function () { branchChat(this); });
      copy.parentNode.append(button);
    }
  }
  function chatBar(list) {
    var bar = list.parentNode.querySelector(".yk-chatbar");
    if (!bar) {
      var more = el("button", { type: "button", class: "yk-icon", "aria-label": "Export and import chats", title: "Export and import chats" }, [glyph("more")]);
      var pick = el("input", { type: "file", accept: ".json,.zip", hidden: "" });
      pick.addEventListener("change", function () {
        var file = pick.files[0];
        pick.value = "";
        if (file) importChats(file);
      });
      var one = el("div", { class: "yk-group yk-one" }, [
        actionRow("text", "Export this chat as Markdown", function () { exportChats(false, "md"); }),
        actionRow("code", "Export this chat as JSON", function () { exportChats(false, "json"); }),
      ]);
      var all = el("div", { class: "yk-group yk-all" }, [
        actionRow("text", "Export all chats as Markdown", function () { exportChats(true, "md"); }),
        actionRow("code", "Export all chats as JSON", function () { exportChats(true, "json"); }),
      ]);
      var panel = el("div", { class: "yk-panel" }, [one, all, el("div", { class: "yk-group" }, [
        actionRow("merge", "Import chats…", function () { closePanel(); pick.click(); }),
      ])]);
      bar = el("div", { class: "yk-chatbar" }, [more, panel, pick]);
      disclose(bar, more, panel, false, function () {
        one.hidden = openChat() < 0;
        all.hidden = !chatRows().length;
      });
      list.before(bar);
    }
    bar.querySelector(".yk-icon").disabled = chatsBusy;
    var note = list.parentNode.querySelector(".yk-chats-note");
    if (!chatsSay) { if (note) note.remove(); return bar; }
    if (!note) {
      note = el("div", { class: "yk-files-note yk-chats-note", role: "status" }, [
        el("span"), el("button", { type: "button", text: "Show them", on: { click: function () { window.location.reload(); } } }),
      ]);
      bar.after(note);
    }
    note.classList.toggle("wrong", chatsWrong);
    if (note.firstChild.textContent !== chatsSay) note.firstChild.textContent = chatsSay;
    // The page reads its list of chats only when it opens.
    note.lastChild.hidden = !chatsNew || chatsBusy;
    return bar;
  }
  function chatFind() {
    var list = chatPage() && document.querySelector("main .border-e .overflow-y-auto");
    if (!list) return;
    var bar = chatBar(list);
    var items = list.querySelectorAll("ul > li");
    var box = list.parentNode.querySelector(".yk-find");
    if (!box) {
      if (!items.length) return;
      box = el("input", { type: "search", class: "yk-find", placeholder: "Search chats", "aria-label": "Search chats" });
      box.value = finding.words;
      box.addEventListener("input", function () { findChats(box.value); });
      bar.prepend(box);
    }
    // The rows read for the search, while they are still the list's.
    var rows = finding.rows && finding.rows.length === items.length ? finding.rows : null;
    var shown = 0;
    for (var i = 0; i < items.length; i++) {
      var title = items[i].querySelector("button > span.truncate");
      var hit = !finding.words ? { at: -1 }
        : rows ? finding.hits[rows[i].id]
        : title && hasAll(title.textContent, wordsOf(finding.words)) ? { at: -1 } : null;
      if (items[i].hidden === !!hit) items[i].hidden = !hit;
      if (hit) shown++;
      if (!title) continue;
      var button = title.parentNode;
      var around = (hit && hit.around) || "";
      var line = button.querySelector(".yk-around");
      if (!around) { if (line) line.remove(); }
      else if (!line) button.append(el("span", { class: "yk-around", text: around }));
      else if (line.textContent !== around) line.textContent = around;
      button.ykHit = around ? hit : null;
      if (!button.ykFinds) {
        button.ykFinds = true;
        button.addEventListener("click", function () { if (this.ykHit) showFound(this.ykHit); });
      }
    }
    var none = list.querySelector(".yk-none-found");
    if (shown || !items.length) { if (none) none.remove(); }
    else if (!none) list.append(el("p", { class: "yk-none-found", text: "No chats found" }));
  }

  // Files in a chat. The page takes pictures and a few kinds of text by
  // itself; a PDF becomes its text, which the gateway on this PC reads, and
  // code, logs and the like become plain text, before the page sees them.
  var PICTURES = /^image\/(png|jpeg|webp|gif)$/;
  var TEXTS = /\.(txt|md|markdown|csv|tsv|json|log)$/i;
  var filesError = "";
  var filesBusy = 0;
  function taken(file) {
    return PICTURES.test(file.type) || /^text\/|^application\/json$/.test(file.type) || TEXTS.test(file.name);
  }
  function asText(file, text) { return new File([text], file.name, { type: "text/plain" }); }
  function plainFile(file) {
    if (taken(file)) return Promise.resolve(file);
    if (file.type === "application/pdf" || /\.pdf$/i.test(file.name)) {
      return fetch(SHARE_API + "/pdf", { method: "POST", headers: { "Content-Type": "application/pdf" }, body: file }).then(function (answer) {
        return answer.json().then(function (data) {
          if (!answer.ok) throw new Error(file.name + ": " + (data.error && data.error.message || "This PDF could not be read."));
          return asText(file, data.text);
        });
      }, function () {
        throw new Error("PDFs cannot be read now. Stop and start " + AI + " in " + PRODUCT + ", then try again.");
      });
    }
    // The page says itself what is too large, or no text.
    if (file.size > 512000) return Promise.resolve(file);
    return file.text().then(function (text) { return text.indexOf("\0") < 0 ? asText(file, text) : file; });
  }
  function fileInput() { return chatPage() && document.querySelector('main input[type="file"][multiple]'); }
  function giveFiles(event, list) {
    var files = Array.prototype.slice.call(list || []);
    var input = fileInput();
    if (!input || event.ykDone || !files.length || files.every(taken)) return;
    event.preventDefault();
    event.stopImmediatePropagation();
    filesError = "";
    filesBusy++;
    schedule();
    Promise.all(files.map(function (file) {
      return plainFile(file).catch(function (e) { filesError = e.message; return null; });
    })).then(function (ready) {
      filesBusy--;
      var give = new DataTransfer();
      ready.forEach(function (file) { if (file) give.items.add(file); });
      var target = fileInput();
      if (give.files.length && target) {
        target.files = give.files;
        var change = new Event("change", { bubbles: true });
        change.ykDone = true;
        target.dispatchEvent(change);
      }
      schedule();
    });
  }
  document.addEventListener("change", function (e) {
    if (e.target === fileInput()) giveFiles(e, e.target.files);
  }, true);
  document.addEventListener("paste", function (e) { giveFiles(e, e.clipboardData && e.clipboardData.files); }, true);
  document.addEventListener("drop", function (e) {
    var input = fileInput();
    if (!input || !input.parentNode.contains(e.target)) return;
    giveFiles(e, e.dataTransfer && e.dataTransfer.files);
    // The page ends its own mark for a drop only when it gets one.
    if (e.defaultPrevented) input.parentNode.dispatchEvent(new DragEvent("dragleave", { bubbles: true }));
  }, true);
  /** Under the files: where they go, or why one could not be read. */
  function chatFiles() {
    var input = fileInput();
    if (!input) return;
    if (input.accept) input.removeAttribute("accept");
    var any = input.parentNode.querySelector(":scope > .mb-2.flex-wrap > .rounded-lg");
    var says = filesError || (filesBusy ? "Reading…" : any ? "Attached files go to the provider of the model that answers." : "");
    var note = input.parentNode.querySelector(".yk-files-note");
    if (!says) { if (note) note.remove(); return; }
    if (!note) { note = el("p", { class: "yk-files-note", role: "status" }); input.before(note); }
    note.classList.toggle("wrong", !!filesError);
    if (note.textContent !== says) note.textContent = says;
  }
  document.addEventListener("input", function (e) {
    if (filesError && e.target.tagName === "TEXTAREA") { filesError = ""; schedule(); }
  }, true);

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
    }, function (e) { sharedError = e.message; }).then(function () { drawShared(); drawHome(); schedule(); });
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

  /** A QR code as the gateway gives it: `side` squares a row, 1 for a dark one. */
  function qrCode(code, label) {
    if (!code) return null;
    var path = "";
    for (var i = 0; i < code.dark.length; i++) {
      if (code.dark[i] === "1") path += "M" + (i % code.side) + " " + Math.floor(i / code.side) + "h1v1h-1z";
    }
    var box = el("div", { class: "yk-qr", role: "img", "aria-label": label });
    box.innerHTML = '<svg viewBox="0 0 ' + code.side + " " + code.side + '" shape-rendering="crispEdges"><path d="' + path + '"/></svg>';
    return box;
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
      s.code ? el("div", { class: "yk-scan" }, [
        qrCode(s.code, "QR code of the page for devices"),
        el("p", { class: "yk-note", text: "Scan it with a phone on the same network. The page asks for a key; the QR code of a new key fills it in." }),
      ]) : null,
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
        madeKey.code ? el("div", { class: "yk-scan" }, [
          qrCode(madeKey.code, "QR code that signs a device in with this key"),
          el("p", { class: "yk-note", text: "Scan it with the phone to sign it in. Anyone with the code or the key can use it." }),
        ]) : null,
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
    // The key is not kept, so its code can only be made anew.
    var renew = el("button", { type: "button", class: "yk-btn quiet small", text: "New QR code" });
    renew.addEventListener("click", function () {
      if (!window.confirm("Make a new QR code for “" + k.name + "”? It gets a new key. Devices that use the old one must sign in again.")) return;
      renew.disabled = true;
      shareCall("POST", "/keys/" + k.id + "/renew").then(function (data) {
        madeKey = data;
        return loadShared();
      }, function (e) { sharedError = e.message; drawShared(); }).then(function () {
        var made = document.querySelector(".yk-made");
        if (made) made.scrollIntoView({ block: "center" });
      });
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
      el("td", { class: "yk-row-actions" }, [k.revoked || ended ? null : renew, toggle, remove]),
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

  // The header's menu and its right side are the product's own; the
  // dashboard's stay in the page, hidden, to open its search and settings
  // from. Keys, which reach the models, belong to Models; Agents,
  // which use them, to Routing.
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

  // Drawn on a 16-pixel grid.
  var GLYPHS = {
    chart: "M2.5 13.5h11M4.5 11V7.5M8 11V3.5M11.5 11V6",
    list: "M5.5 4h8M5.5 8h8M5.5 12h8M2.5 4h.01M2.5 8h.01M2.5 12h.01",
    chat: "M2.5 4.5a2 2 0 0 1 2-2h7a2 2 0 0 1 2 2v4a2 2 0 0 1-2 2H7l-3 3v-3a1.6 1.6 0 0 1-1.5-2z",
    image: "M3.5 2.5h9a1 1 0 0 1 1 1v9a1 1 0 0 1-1 1h-9a1 1 0 0 1-1-1v-9a1 1 0 0 1 1-1zM2.5 11l3-3 3 3 2-2 3 3M10.5 5.5h.01",
    video: "M2.5 4.5h7.5v7H2.5zM10 7l3.5-2v6L10 9",
    audio: "M3 6.5v3M5.5 4.5v7M8 2.5v11M10.5 5v6M13 6.5v3",
    dots: "M4 4h.01M8 6h.01M12 3.5h.01M5 9.5h.01M11 9h.01M8 12.5h.01M13 12.5h.01M3 13h.01",
    split: "M8 13.5V9M8 9L3.5 4.5M8 9l4.5-4.5M3.5 7.5v-3h3M9.5 4.5h3v3",
    search: "M7 11.5a4.5 4.5 0 1 0 0-9 4.5 4.5 0 0 0 0 9zM10.3 10.3l3.2 3.2",
    merge: "M3 3.5c0 4 5 2 5 6v4M13 3.5c0 4-5 2-5 6M6 11.5l2 2 2-2",
    key: "M5.5 13a2.8 2.8 0 1 0 0-5.6 2.8 2.8 0 0 0 0 5.6zM7.5 8.3l5.5-5.5M10.8 5l2 2",
    network: "M8 5.5v2.5M4 10.5V8h8v2.5M6.5 2.5h3v3h-3zM2.5 10.5h3v3h-3zM10.5 10.5h3v3h-3z",
    bot: "M4 5.5h8a1.5 1.5 0 0 1 1.5 1.5v4.5A1.5 1.5 0 0 1 12 13H4a1.5 1.5 0 0 1-1.5-1.5V7A1.5 1.5 0 0 1 4 5.5zM8 5.5v-3M6 9h.01M10 9h.01",
    copy: "M6 5.5h6.5a1 1 0 0 1 1 1V13a1 1 0 0 1-1 1H6a1 1 0 0 1-1-1V6.5a1 1 0 0 1 1-1zM2.5 10.5V3a1 1 0 0 1 1-1H10",
    settings: "M2.5 4.5h6M12 4.5h1.5M2.5 11.5H4M7.5 11.5h6M10.2 6.2a1.7 1.7 0 1 0 0-3.4 1.7 1.7 0 0 0 0 3.4zM5.8 13.2a1.7 1.7 0 1 0 0-3.4 1.7 1.7 0 0 0 0 3.4z",
    book: "M8 4C6.5 2.8 4.5 2.5 2.5 2.5v10c2 0 4 .3 5.5 1.5 1.5-1.2 3.5-1.5 5.5-1.5v-10C11.5 2.5 9.5 2.8 8 4zM8 4v10",
    pulse: "M2 8h2.5l1.5-4 3 8 1.5-4H14",
    code: "M5.5 4.5L2 8l3.5 3.5M10.5 4.5L14 8l-3.5 3.5",
    data: "M3 4c0-1.1 2.2-2 5-2s5 .9 5 2-2.2 2-5 2-5-.9-5-2zM3 4v8c0 1.1 2.2 2 5 2s5-.9 5-2V4M3 8c0 1.1 2.2 2 5 2s5-.9 5-2",
    text: "M4 2h5.5L13 5.5V13a1 1 0 0 1-1 1H4a1 1 0 0 1-1-1V3a1 1 0 0 1 1-1zM5.5 7h5M5.5 9.3h5M5.5 11.6h3",
    branch: "M4.5 5.5v5M4.5 5.5a1.5 1.5 0 1 0 0-3 1.5 1.5 0 0 0 0 3zM4.5 13.5a1.5 1.5 0 1 0 0-3 1.5 1.5 0 0 0 0 3zM11.5 6.5a1.5 1.5 0 1 0 0-3 1.5 1.5 0 0 0 0 3zM11.5 6.5c0 3-3 3-5.5 4",
    more: "M3.5 8h.01M8 8h.01M12.5 8h.01",
    down: "M4.5 6.5L8 10l3.5-3.5",
  };
  function glyph(name) {
    var span = el("span", { class: "yk-glyph", "aria-hidden": "true" });
    span.innerHTML = '<svg viewBox="0 0 16 16"><path d="' + GLYPHS[name] + '"/></svg>';
    return span;
  }

  // Path, name, what it is for, picture.
  var DASHBOARD_PAGES = [
    [HOME_PATH, "Overview", "How your models, address and sharing stand", "chart"],
    ["/logs", "Logs", "What the router did, line by line", "list"],
  ];
  var MODEL_PAGES = [
    ["/models/chat", "Chat models", "Cloud and local, in answering order", "chat"],
    ["/models/image", "Image", "Make pictures from words", "image"],
    ["/models/video", "Video", "Make short clips", "video"],
    ["/models/audio", "Audio", "Speech to text, and text to speech", "audio"],
    ["/models/embeddings", "Embeddings", "Compare and find texts by meaning", "dots"],
    ["/models/decision", "Decision", "Quick picks between choices", "split"],
    ["/models/search", "Search", "Web search for your models", "search"],
    ["/models/fusion", "Fusion", "Several models, one answer", "merge"],
    ["/keys", "Keys", "Connect the providers you use", "key"],
  ];
  var ROUTING_PAGES = [
    [ROUTING_PATH, "Your network", "Share your AI and apps with other devices", "network"],
    ["/agents", "Agents", "Assistants and coding tools that use your models", "bot"],
  ];
  var MENU = [
    { path: HOME_PATH, name: "Dashboard", pages: DASHBOARD_PAGES, also: ["/logs"] },
    { path: "/models", name: "Models", pages: MODEL_PAGES, also: ["/keys"], wide: true },
    { path: "/playground", name: AI, face: true },
    { path: ROUTING_PATH, name: "Routing", pages: ROUTING_PAGES, also: ["/agents"] },
  ];

  var openPanel = null;
  function closePanel(focus) {
    var open = openPanel;
    if (!open) return;
    openPanel = null;
    open.panel.hidden = true;
    open.button.setAttribute("aria-expanded", "false");
    if (focus) open.button.focus();
  }
  /** `button` shows and hides `panel`; both are in `box`, which also opens it when `hover`. */
  function disclose(box, button, panel, hover, before) {
    var me = { button: button, panel: panel };
    var timer = 0, byHover = false;
    panel.hidden = true;
    button.setAttribute("aria-expanded", "false");
    function show(hovered) {
      if (openPanel === me) return;
      closePanel();
      if (before) before();
      byHover = hovered;
      openPanel = me;
      panel.hidden = false;
      button.setAttribute("aria-expanded", "true");
    }
    button.addEventListener("click", function () {
      clearTimeout(timer);
      // A click on what pointing at it opened keeps it open.
      if (openPanel === me && !byHover) closePanel();
      else { show(false); byHover = false; }
    });
    if (hover) {
      box.addEventListener("pointerenter", function (event) {
        if (event.pointerType !== "mouse") return;
        clearTimeout(timer);
        timer = setTimeout(function () { show(true); }, 90);
      });
      box.addEventListener("pointerleave", function () {
        clearTimeout(timer);
        timer = setTimeout(function () { if (openPanel === me && byHover) closePanel(); }, 200);
      });
    }
    box.addEventListener("focusout", function (event) {
      if (openPanel === me && event.relatedTarget && !box.contains(event.relatedTarget)) closePanel();
    });
    box.addEventListener("keydown", function (event) {
      if (event.key === "Escape" && openPanel === me) {
        event.stopPropagation();
        closePanel(true);
        return;
      }
      var step = event.key === "ArrowDown" ? 1 : event.key === "ArrowUp" ? -1 : 0;
      if (!step || (openPanel !== me && event.target !== button)) return;
      event.preventDefault();
      show(false);
      var rows = [].filter.call(panel.querySelectorAll("a, button"), function (row) { return row.getClientRects().length; });
      var now = rows.indexOf(document.activeElement);
      rows[now < 0 ? (step > 0 ? 0 : rows.length - 1) : (now + step + rows.length) % rows.length].focus();
    });
  }
  document.addEventListener("pointerdown", function (event) {
    if (openPanel && !openPanel.panel.parentNode.contains(event.target)) closePanel();
  }, true);

  function pageRow(page, short) {
    var link = pageLink(page[0], "", "yk-row");
    link.append(glyph(page[3]), el("span", { class: "yk-row-text" }, [
      el("b", { text: page[1] }), short ? null : el("small", { text: page[2] }),
    ]));
    link.addEventListener("click", function () { closePanel(); });
    return link;
  }
  function actionRow(icon, text, run) {
    return el("button", { type: "button", class: "yk-row", on: { click: run } }, [
      glyph(icon), el("span", { class: "yk-row-text" }, [el("b", { text: text })]),
    ]);
  }
  function copyRow(text, get) {
    var row = actionRow("copy", text, function () {
      var label = row.querySelector("b");
      function say(what) {
        label.textContent = what;
        setTimeout(function () { label.textContent = text; }, 1500);
      }
      Promise.resolve(get()).then(function (value) {
        if (!value) throw new Error();
        return navigator.clipboard.writeText(value);
      }).then(function () { say("Copied"); }, function () { say("Could not copy"); });
    });
    return row;
  }

  /** Opens the dashboard's own settings from its hidden menu. Its rows have no
   *  names to go by, only places: Upgrade, Settings and Updates, a line, then
   *  the account. That is left out of ours: this PC is signed in by itself,
   *  and again right after signing out. */
  function openSettings() {
    closePanel();
    var trigger = document.querySelector('header .ms-auto:not(.yk-right) [aria-haspopup="menu"]');
    if (!trigger) return;
    var root = document.documentElement;
    root.classList.add("yk-quiet");
    trigger.click();
    var tries = 0;
    (function find() {
      var line = document.querySelector('[role="menu"] > [role="separator"]');
      if (!line) {
        if (++tries < 40) setTimeout(find, 25);
        else root.classList.remove("yk-quiet");
        return;
      }
      var rows = [].slice.call(line.parentElement.children);
      var row = rows[rows.indexOf(line) - 2];
      if (row) row.click();
      setTimeout(function () { root.classList.remove("yk-quiet"); }, 300);
    })();
  }

  function pagesMenu() {
    var nav = el("nav", { class: "yk-nav", "aria-label": "Pages" });
    MENU.forEach(function (item) {
      var link = pageLink(item.path, "", "yk-top");
      if (item.face) {
        var mark = el("span", { class: "yk-hask", "aria-hidden": "true" });
        mark.innerHTML = face();
        link.append(mark);
      }
      link.append(el("span", { text: item.name }));
      var box = el("div", { class: "yk-item" }, [link]);
      box.dataset.path = item.path;
      if (item.pages) {
        var more = el("button", { type: "button", class: "yk-more", "aria-label": item.name + " pages" }, [glyph("down")]);
        var panel = el("div", { class: "yk-panel" + (item.wide ? " wide" : "") }, item.pages.map(function (page) { return pageRow(page); }));
        box.append(more, panel);
        disclose(box, more, panel, true);
        link.addEventListener("click", function () { closePanel(); });
      }
      nav.append(box);
    });
    return nav;
  }

  function rightSide() {
    var search = el("button", { type: "button", class: "yk-search", "aria-label": "Search pages, models and actions" }, [
      glyph("search"), el("span", { text: "Search" }), el("kbd", { text: /Mac/.test(navigator.platform) ? "⌘ K" : "Ctrl K" }),
    ]);
    search.addEventListener("click", function () {
      closePanel();
      var own = document.querySelector("header .ms-auto:not(.yk-right) button:not([aria-haspopup])");
      if (own) own.click();
    });
    var sharing = pageLink(ROUTING_PATH, "", "yk-status");
    sharing.append(el("i"), el("span"));
    var theme = el("button", { type: "button", class: "yk-theme", on: { click: cycle } });
    theme.innerHTML = ICONS;

    var more = el("button", { type: "button", class: "yk-icon", "aria-label": "Menu", title: "Menu" }, [glyph("more")]);
    var mark = el("span", { class: "yk-hask", "aria-hidden": "true" });
    mark.innerHTML = face();
    var phone = [DASHBOARD_PAGES[0], MODEL_PAGES[0], ["/playground", AI, "", "chat"], ROUTING_PAGES[0], MODEL_PAGES[8], ROUTING_PAGES[1], DASHBOARD_PAGES[1]];
    var guide = GUIDE ? el("a", { class: "yk-row", href: GUIDE, target: "_blank", rel: "noopener" }, [
      glyph("book"), el("span", { class: "yk-row-text" }, [el("b", { text: "Guide" })]),
    ]) : null;
    var panel = el("div", { class: "yk-panel yk-end" }, [
      el("div", { class: "yk-about" }, [mark, el("span", { class: "yk-row-text" }, [
        el("b", { text: NAME }), el("small", { text: "Runs on this PC, at " + window.location.host }),
      ])]),
      el("div", { class: "yk-group yk-phone" }, phone.map(function (page) { return pageRow(page, true); })),
      el("div", { class: "yk-group" }, [
        copyRow("Copy the address for apps", function () { return window.location.origin + "/v1"; }),
        copyRow("Copy the key for apps", function () {
          return api("/api/settings/api-key").then(function (told) { return told.apiKey; });
        }),
      ]),
      el("div", { class: "yk-group" }, [actionRow("settings", "Settings", openSettings), guide]),
    ]);
    var box = el("div", { class: "yk-item" }, [more, panel]);
    disclose(box, more, panel, false);
    return el("div", { class: "yk-right" }, [search, sharing, theme, box]);
  }

  var askedSharing = 0;
  function menu(header) {
    var row = header.firstElementChild;
    if (!row || !header.querySelector('nav a[href="/playground"]')) return;
    if (!header.classList.contains("yk-own")) header.classList.add("yk-own");
    if (!row.querySelector(".yk-nav")) {
      row.append(pagesMenu(), rightSide());
      apply(choice());
    }
    MENU.forEach(function (item) {
      var box = row.querySelector('.yk-item[data-path="' + item.path + '"]');
      var here = at(item.path) || (item.also || []).some(at);
      var top = box.firstElementChild;
      if (top.hasAttribute("aria-current") !== here) {
        if (here) top.setAttribute("aria-current", "true"); else top.removeAttribute("aria-current");
      }
    });
    var rows = row.querySelectorAll("a.yk-row[href^='/']");
    for (var i = 0; i < rows.length; i++) {
      var shown = at(rows[i].getAttribute("href"));
      if (rows[i].hasAttribute("aria-current") === shown) continue;
      if (shown) rows[i].setAttribute("aria-current", "page"); else rows[i].removeAttribute("aria-current");
    }
    // Whether anything is shared, asked again every minute at most.
    if (Date.now() - askedSharing > 60000 && !document.hidden) {
      askedSharing = Date.now();
      loadShared();
    }
    var status = row.querySelector(".yk-status");
    var on = !!(sharedState && sharedState.on);
    var says = on ? "Shared" : "Not shared";
    if (status.hidden !== !sharedState) status.hidden = !sharedState;
    if (status.classList.contains("on") !== on) status.classList.toggle("on", on);
    if (status.lastElementChild.textContent !== says) {
      status.lastElementChild.textContent = says;
      status.title = on ? "Other devices on your network can use this with a key. Open Routing" : "Only this PC can use this. Open Routing";
    }
  }

  function tabsOf(pages) { return pages.map(function (page) { return [page[0], page[1]]; }); }
  var ROUTING_TABS = tabsOf(ROUTING_PAGES);
  var MODEL_TABS = tabsOf(MODEL_PAGES);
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
  function api(path, body) {
    var token = null;
    try { token = localStorage.getItem("freellmapi_dashboard_token"); } catch (e) {}
    if (!token) return Promise.reject(new Error("Not signed in."));
    var asked = { headers: { Authorization: "Bearer " + token } };
    if (body) { asked.method = "POST"; asked.headers["Content-Type"] = "application/json"; asked.body = JSON.stringify(body); }
    return fetched.call(window, path, asked).then(function (answer) {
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
    document.documentElement.classList.toggle("yk-chat", chatPage());
    rename(document.body);
    logo();
    premium();
    setup();
    avatar();
    chatBox();
    chatFind();
    chatBranch();
    chatFiles();
    shared();
    home();
    tabs();
    agents();
    modelPicks();
    marks();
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
