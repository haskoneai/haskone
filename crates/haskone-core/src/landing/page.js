// The landing page's live part: reads the running stack's figures from
// status.json (written by `haskone-dev start` every 2 seconds) and draws the
// tiles, curves and server rows the way the app's Localhost page does.
(function () {
  "use strict";
  var SAMPLES = 60;
  var POLL = 2000;
  var logos = JSON.parse(document.getElementById("logos").textContent);
  var names = JSON.parse(document.getElementById("names").textContent);
  var $ = function (id) { return document.getElementById(id); };
  var history = { cpu: [], mem: [] };
  var unitHistory = {};
  var shown = {};

  function push(list, value) {
    list.push(value);
    if (list.length > SAMPLES) list.shift();
  }

  function bytes(n) {
    if (n == null) return "—";
    var units = ["B", "KB", "MB", "GB", "TB"], i = 0;
    while (n >= 1024 && i < units.length - 1) { n /= 1024; i++; }
    return (i === 0 ? n.toFixed(0) : n.toFixed(1)) + " " + units[i];
  }

  // The greeting for the hour, with the same parts of the day as the app's
  // Welcome page (5-12 morning, 12-18 afternoon, then evening).
  function greet() {
    var hour = new Date().getHours();
    var text = hour >= 5 && hour < 12 ? "Good morning"
      : hour >= 12 && hour < 18 ? "Good afternoon"
      : hour >= 18 && hour < 23 ? "Good evening" : "Hello, night owl";
    var node = $("greet");
    if (node && node.textContent !== text) node.textContent = text;
  }
  greet();
  setInterval(greet, 60000);

  function percent(n) { return n == null ? "—" : n.toFixed(1) + "%"; }

  function upTime(seconds) {
    if (seconds == null) return "—";
    var m = Math.floor(seconds / 60), h = Math.floor(m / 60), d = Math.floor(h / 24);
    if (m < 1) return seconds + (seconds === 1 ? " second" : " seconds");
    if (h < 1) return m + (m === 1 ? " minute" : " minutes");
    if (d < 1) return h + " h " + (m % 60) + " min";
    return d + " d " + (h % 24) + " h";
  }

  // A number that eases to its new value, as the app's figures do.
  function tween(el, value, format) {
    if (!el) return;
    var from = shown[el.id];
    shown[el.id] = value;
    if (value == null || from == null || matchMedia("(prefers-reduced-motion: reduce)").matches) {
      el.textContent = format(value);
      return;
    }
    var start = performance.now(), length = 250;
    (function frame(now) {
      var t = Math.min(1, (now - start) / length);
      var eased = 1 - Math.pow(1 - t, 3);
      el.textContent = format(from + (value - from) * eased);
      if (t < 1 && shown[el.id] === value) requestAnimationFrame(frame);
    })(start);
  }

  // A curve over the last samples across the whole width, as in the app:
  // the time before the first sample is a flat line at zero.
  // `across`: how many values the width stands for.
  function curve(svg, values, top, across) {
    if (!svg) return;
    var line = svg.querySelector(".line"), area = svg.querySelector(".area");
    var samples = Math.max(2, across || SAMPLES);
    var step = 100 / (samples - 1), offset = samples - values.length;
    var points = offset > 0 ? ["0 30", ((offset - 1) * step).toFixed(2) + " 30"] : [];
    values.forEach(function (v, i) {
      var y = 30 - Math.min(1, (v || 0) / top) * 28;
      points.push(((offset + i) * step).toFixed(2) + " " + y.toFixed(2));
    });
    if (points.length < 2) points.unshift("0 30");
    var d = "M" + points.join(" L");
    line.setAttribute("d", d);
    area.setAttribute("d", d + " L100 30 L0 30 Z");
  }

  // php-1, php-2 → php; php-8.3-1 → php-8.3: one card per PHP pool.
  function unitOf(name) {
    var m = /^(php(?:-[\d.]+)?)-\d+$/.exec(name);
    // The local models' server is part of the AI router.
    return m ? m[1] : name === "llamacpp" ? "ai" : name;
  }

  var RANK = { failed: 5, restarting: 4, starting: 3, stopping: 2, running: 1, stopped: 0 };

  function units(servers) {
    var byName = {}, order = [];
    servers.forEach(function (s) {
      var key = unitOf(s.name);
      var u = byName[key];
      if (!u) {
        u = byName[key] = { name: key, servers: [], cpu: null, memory: null, state: s.state, since: s.since };
        order.push(u);
      }
      u.servers.push(s);
      if (s.cpu != null) u.cpu = (u.cpu || 0) + s.cpu;
      if (s.memory != null) u.memory = (u.memory || 0) + s.memory;
      if ((RANK[s.state] || 0) > (RANK[u.state] || 0)) u.state = s.state;
      if (s.since && (!u.since || s.since < u.since)) u.since = s.since;
    });
    return order;
  }

  var STATES = {
    running: ["Running", "ok"], starting: ["Starting", "busy"], restarting: ["Restarting", "busy"],
    stopping: ["Stopping", "busy"], stopped: ["Stopped", ""], failed: ["Failed", "warn"]
  };

  function mood(el, state) {
    var s = STATES[state] || [state, ""];
    el.innerHTML = '<i class="dot ' + s[1] + '"></i><span></span>';
    el.lastChild.textContent = s[0];
  }

  // What a server is called: apache is "Apache HTTP Server", php-8.3 is
  // PHP, and a Node app (app-<site>) goes by its project's name.
  function title(name) {
    if (/^app-/.test(name)) return name.slice(4);
    var known = names[/^php/.test(name) ? "php" : name];
    return known ? known[0] : name;
  }

  function version(name) {
    var own = /^php-([\d.]+)$/.exec(name);
    if (own) return own[1];
    var known = names[name];
    return known ? known[1] : "";
  }

  function logo(name) {
    if (/^php/.test(name)) return logos.php;
    if (name === "database") return logos.database;
    if (/^app-/.test(name)) return logos.nodedotjs;
    return logos[name] || logos.server;
  }

  function describe(u, now) {
    var parts = /^app-/.test(u.name) ? ["Node app"] : [];
    if (version(u.name)) parts.push(version(u.name));
    var ports = u.servers.map(function (s) { return s.port; }).filter(Boolean).sort(function (a, b) { return a - b; });
    // The local models' server is a part of the router, not a pool of it.
    var main = u.servers.filter(function (s) { return s.name === u.name; })[0];
    if (u.servers.length > 1 && !main) {
      parts.push(u.servers.length + " processes");
      if (ports.length) parts.push("Ports " + ports[0] + "–" + ports[ports.length - 1]);
    } else {
      var s = main || u.servers[0];
      if (s.port) parts.push("Port " + s.port);
      if (s.pid) parts.push("PID " + s.pid);
    }
    if (u.state === "running" && u.since) parts.push("Up " + upTime(now - u.since));
    var why = u.servers.filter(function (s) { return s.state === "failed" && s.reason; })[0];
    if (u.state === "failed" && why) parts.push(why.reason);
    return parts.join(" · ");
  }

  function row(u) {
    var el = document.createElement("div");
    el.className = "row";
    el.innerHTML = '<div class="name">' + logo(u.name) + '<b></b></div><span class="state"></span><small class="about"></small>' +
      '<svg class="curve cpu" viewBox="0 0 100 30" preserveAspectRatio="none" aria-hidden="true"><path class="area"/><path class="line"/></svg>' +
      '<span class="num"></span><span class="num"></span>';
    el.querySelector("b").textContent = title(u.name);
    return el;
  }

  function count(n) { return n == null ? "—" : Math.round(n).toLocaleString("en-US"); }

  // The figures from files, and the projects' addresses: the local domain's
  // first once it works.
  var lastDomain = null;
  function files(data) {
    var domain = $("projects").dataset.domain;
    $("k-projects").textContent = $("projects").querySelector(".count").textContent;
    $("k-domain").textContent = "." + domain;
    if (!data) return;
    var f = data.figures;
    tween($("k-requests"), f.hours.reduce(function (a, b) { return a + b; }, 0), count);
    $("k-requests-sub").textContent = "Failed: " + count(f.failed);
    curve($("c-requests"), f.hours, Math.max(1, Math.max.apply(null, f.hours)), f.hours.length);
    $("k-databases").textContent = bytes(f.database);
    $("k-databases-sub").textContent = f.database == null ? "Off" : title("database") + " " + version("database");
    $("k-disk").textContent = bytes(f.disk);
    $("k-disk-sub").textContent = "Without builds";
    $("k-domain-sub").textContent = data.domain ? (data.domain === "https" ? "On · HTTPS" : "On") : "Off";
    $("k-projects-sub").textContent = "*." + (data.domain ? domain : "localhost");
    if (data.domain === lastDomain) return;
    lastDomain = data.domain;
    Array.prototype.forEach.call(document.querySelectorAll("article"), function (a) {
      var open = a.querySelector(".open"), other = a.querySelector(".other");
      var url = data.domain ? a.dataset[data.domain] : other.href;
      open.href = url;
      open.querySelector("small").textContent = url.replace(/\/$/, "");
      other.hidden = !data.domain;
    });
  }

  function render(data) {
    var now = data.time;
    var list = units(data.servers);
    var running = list.filter(function (u) { return u.state === "running"; }).length;
    var cpu = null, mem = null, since = null;
    list.forEach(function (u) {
      if (u.cpu != null) cpu = (cpu || 0) + u.cpu;
      if (u.memory != null) mem = (mem || 0) + u.memory;
      if (u.since && (!since || u.since < since)) since = u.since;
    });
    push(history.cpu, cpu);
    push(history.mem, mem);
    var peak = function (a) { return a.reduce(function (m, v) { return v != null && v > m ? v : m; }, 0); };

    tween($("k-servers"), running, function (v) { return v == null ? "—" : Math.round(v).toString(); });
    $("k-servers-sub").textContent = "of " + list.length + " running";
    tween($("k-cpu"), cpu, percent);
    $("k-cpu-sub").textContent = "Peak " + percent(peak(history.cpu));
    tween($("k-mem"), mem, bytes);
    $("k-mem-sub").textContent = "Peak " + bytes(peak(history.mem));
    curve($("c-cpu"), history.cpu, Math.max(5, peak(history.cpu) * 1.25));
    curve($("c-mem"), history.mem, Math.max(1, peak(history.mem) * 1.25));

    var all = list.length && list.every(function (u) { return u.state === "running"; });
    var failed = list.some(function (u) { return u.state === "failed"; });
    $("dot").className = "dot " + (failed ? "warn" : all ? "ok" : "busy");
    $("state").textContent = failed ? "A server failed" : all ? "Server running" : "Starting";
    $("state-note").textContent = location.origin + (since ? " · Up time " + upTime(now - since) : "");

    var box = $("server-list");
    var seen = {};
    list.forEach(function (u) {
      seen[u.name] = true;
      var h = unitHistory[u.name] || (unitHistory[u.name] = []);
      push(h, u.cpu);
      var el = box.querySelector('[data-unit="' + CSS.escape(u.name) + '"]');
      if (!el) {
        el = row(u);
        el.dataset.unit = u.name;
        box.appendChild(el);
        var none = box.querySelector(".none");
        if (none) none.remove();
      }
      el.querySelector(".about").textContent = describe(u, now);
      var figs = el.querySelectorAll(".num");
      figs[0].textContent = u.state === "running" ? percent(u.cpu) : "";
      figs[1].textContent = u.state === "running" ? bytes(u.memory) : "";
      curve(el.querySelector(".curve"), h, Math.max(5, peak(h) * 1.25));
      mood(el.querySelector(".state"), u.state);
    });
    Array.prototype.forEach.call(box.querySelectorAll("[data-unit]"), function (el) {
      if (!seen[el.dataset.unit]) el.remove();
    });
    gateways(data.ai);
    files(data.files);
  }

  // AI routing: the gateways `start` found on this computer (null while it
  // has not looked yet). Redrawn only when the list changes.
  var lastAi = "";
  function gateways(list) {
    if (list == null) return;
    var key = JSON.stringify(list);
    if (key === lastAi) return;
    lastAi = key;
    var box = $("ai-list");
    box.textContent = "";
    if (!list.length) {
      var none = document.createElement("div");
      none.className = "none";
      guide(null);
      none.textContent = "No AI is running on this computer. " + (box.getAttribute("data-router") || "The AI router") +
        ", Ollama and LM Studio show here while they run, with the address apps and coding agents use.";
      box.appendChild(none);
      return;
    }
    list.forEach(function (g, i) {
      var el = document.createElement("div");
      el.className = "row gateway";
      el.innerHTML = '<div class="name">' + (logos[g.id] || logos.server) + '<b></b></div><span class="state"></span>' +
        '<small class="about"></small><div class="acts"></div>';
      el.querySelector("b").textContent = g.name + (g.version ? " " + g.version : "");
      mood(el.querySelector(".state"), "running");
      var facts = [];
      if (g.models != null) facts.push(g.models + (g.models === 1 ? " model" : " models"));
      facts.push(g.api);
      el.querySelector(".about").textContent = facts.join(" · ");
      var acts = el.querySelector(".acts");
      var copy = document.createElement("button");
      copy.type = "button";
      copy.className = "btn";
      var say = function (text) {
        copy.innerHTML = logos.copy + "<span></span>";
        copy.lastChild.textContent = text;
      };
      say("Copy API address");
      copy.addEventListener("click", function () {
        var done = function () {
          say("Copied");
          setTimeout(function () { say("Copy API address"); }, 1500);
        };
        if (navigator.clipboard) navigator.clipboard.writeText(g.api).then(done, function () {});
      });
      acts.appendChild(copy);
      if (g.dashboard) {
        var open = document.createElement("a");
        open.className = "btn primary";
        open.href = g.dashboard;
        open.target = "_blank";
        open.rel = "noopener";
        open.innerHTML = logos.open + "<span>Dashboard</span>";
        acts.appendChild(open);
      }
      box.appendChild(el);
    });
    guide(list.filter(function (g) { return g.dashboard; })[0]);
  }

  // How to use the router from other tools, while it runs: its address and
  // model to copy, and where the key is. The key itself stays in the app.
  function guide(router) {
    var card = $("ai-use");
    card.hidden = !router;
    if (!router) return;
    var box = $("ai-list");
    var product = box.getAttribute("data-product") || "the app";
    var name = box.getAttribute("data-router") || "The AI router";
    card.innerHTML = '<b class="use-title"></b><ol>' +
      '<li><span>Address</span><code></code><button type="button" class="btn small"></button></li>' +
      '<li><span>Model</span><code>auto</code><button type="button" class="btn small"></button><small></small></li>' +
      '<li><span>Key</span><small></small></li></ol>';
    card.querySelector(".use-title").textContent = "Use " + name + " in your own tools";
    var items = card.querySelectorAll("li");
    items[0].querySelector("code").textContent = router.api;
    items[1].querySelector("small").textContent = "picks a model for each request";
    items[2].querySelector("small").textContent = "In " + product + ", on the Intelligence page, under Models, Keys. Or press Connect next to Claude Code, Codex, OpenCode or Aider there, and " + product + " sets it up for you.";
    [[items[0], router.api], [items[1], "auto"]].forEach(function (pair) {
      var button = pair[0].querySelector("button");
      var say = function (text) {
        button.innerHTML = logos.copy + "<span></span>";
        button.lastChild.textContent = text;
      };
      say("Copy");
      button.addEventListener("click", function () {
        if (!navigator.clipboard) return;
        navigator.clipboard.writeText(pair[1]).then(function () {
          say("Copied");
          setTimeout(function () { say("Copy"); }, 1500);
        }, function () {});
      });
    });
  }

  function poll() {
    fetch("/_haskone/status.json", { cache: "no-store" })
      .then(function (r) { return r.ok ? r.json() : null; })
      .then(function (data) {
        if (!data) return;
        // A project folder came or went: the server wrote the page again.
        // Once per change, so a page that could not be written again does
        // not reload over and over.
        var shown = document.getElementById("projects");
        var now = Array.isArray(data.projects) ? data.projects.join("/") : null;
        // Or haskone was updated: the open page is an older one.
        var older = shown && data.edition && data.edition !== shown.getAttribute("data-edition");
        if (older) now = (now || "") + "|" + data.edition;
        if (shown && now !== null && (older || now !== shown.getAttribute("data-names"))) {
          var tried = null;
          try { tried = sessionStorage.getItem("haskone-landing-reload"); } catch (e) {}
          if (tried !== now) {
            try { sessionStorage.setItem("haskone-landing-reload", now); } catch (e) {}
            location.reload();
            return;
          }
        }
        if (data.servers) render(data);
      })
      .catch(function () {})
      .then(function () { setTimeout(poll, POLL); });
  }
  poll();

  // Tabs: the section in view is raised, as in the app.
  var tabs = Array.prototype.slice.call(document.querySelectorAll(".tabs a"));
  function mark(tab) {
    tabs.forEach(function (t) { t.classList.toggle("on", t === tab); });
  }
  function current() {
    var pick = tabs[0];
    tabs.forEach(function (t) {
      var s = document.querySelector(t.getAttribute("href"));
      if (s && s.getBoundingClientRect().top < 120) pick = t;
    });
    // Scrolled to the end: the last section, though its top may not reach
    // the bar. A page too short to scroll stays at its top.
    var end = document.documentElement.scrollHeight - 2;
    if (scrollY > 0 && innerHeight + scrollY >= end) pick = tabs[tabs.length - 1];
    mark(pick);
  }
  addEventListener("scroll", current, { passive: true });
  addEventListener("resize", current);
  current();

  // Theme button: shows the current pick; a click moves System → Light →
  // Dark → System (theme.js keeps the pick and applies it).
  var root = document.documentElement;
  var themeButton = document.querySelector(".theme");
  var ORDER = ["system", "light", "dark"];
  var NAMES = { system: "System theme", light: "Light theme", dark: "Dark theme" };
  function labelTheme() {
    var now = root.dataset.pick || "system";
    var next = ORDER[(ORDER.indexOf(now) + 1) % ORDER.length];
    var text = NAMES[now] + " (click for " + NAMES[next].toLowerCase() + ")";
    themeButton.setAttribute("aria-label", text);
    themeButton.title = text;
  }
  if (themeButton) {
    themeButton.addEventListener("click", function () {
      var now = root.dataset.pick || "system";
      var next = ORDER[(ORDER.indexOf(now) + 1) % ORDER.length];
      if (window.haskoneTheme) window.haskoneTheme(next);
      labelTheme();
    });
    labelTheme();
  }

  // The projects filter, from seven projects on.
  var f = $("filter");
  if (f) {
    var nothing = document.querySelector(".nomatch");
    f.addEventListener("input", function () {
      var q = f.value.trim().toLowerCase(), count = 0;
      document.querySelectorAll("article").forEach(function (a) {
        var hit = q === "" || a.dataset.name.indexOf(q) >= 0;
        a.hidden = !hit;
        if (hit) count++;
      });
      nothing.hidden = count > 0;
    });
  }
})();
