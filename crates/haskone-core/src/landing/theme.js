// Runs in the head, before anything is drawn: data-theme on <html> is the
// pick saved in this browser (light or dark), else the system's, followed
// while the page is open. data-pick names the pick for the switch.
(function () {
  "use strict";
  var KEY = "haskone-landing-theme";
  var root = document.documentElement;
  var system = matchMedia("(prefers-color-scheme: dark)");
  var pick = null;
  try { pick = localStorage.getItem(KEY); } catch (e) { /* storage off */ }
  if (pick !== "light" && pick !== "dark") pick = "system";
  function apply() {
    root.dataset.pick = pick;
    root.dataset.theme = pick === "system" ? (system.matches ? "dark" : "light") : pick;
  }
  apply();
  system.addEventListener("change", apply);
  // page.js calls this from the switch; colours ease over for one change.
  window.haskoneTheme = function (next) {
    pick = next;
    try {
      if (next === "system") localStorage.removeItem(KEY);
      else localStorage.setItem(KEY, next);
    } catch (e) { /* storage off: the pick lasts until the page closes */ }
    root.classList.add("fade");
    apply();
    setTimeout(function () { root.classList.remove("fade"); }, 300);
  };
})();
