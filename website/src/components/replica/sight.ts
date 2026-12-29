// The demo sits in a tab of the home page's window (landing/HeroTabs.tsx).
// While another tab is shown, the demo's panel stays in the page, hidden, and
// an IntersectionObserver still sees it: the demo then holds still, as when it
// is scrolled away.
export function watchCover(el: Element, onChange: (covered: boolean) => void) {
  const panel = el.closest(".ld-shot");
  if (!panel) return () => {};
  const tell = () => onChange(!panel.hasAttribute("data-active"));
  tell();
  const observer = new MutationObserver(tell);
  observer.observe(panel, { attributes: true, attributeFilter: ["data-active"] });
  return () => observer.disconnect();
}
