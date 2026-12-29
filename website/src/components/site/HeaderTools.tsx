"use client";
import { useSiteSearch, useSiteTheme } from "../provider";
import { useEffect, useLayoutEffect, useRef, useState, useSyncExternalStore, type ReactNode } from "react";
import { preloadSearch } from "../search";
import { Icon } from "./Icon";

// Wrapped headers keep the same reading and menu offsets as a single row.
export function MastFrame({ wide, children }: { wide: boolean; children: ReactNode }) {
  const ref = useRef<HTMLElement>(null);
  useLayoutEffect(() => {
    const header = ref.current;
    if (!header) return;
    let previous = Number.parseFloat(getComputedStyle(document.documentElement).getPropertyValue("--header")) || 0;
    const update = () => {
      const height = Math.ceil(header.getBoundingClientRect().height);
      if (height > 0 && height !== previous) {
        previous = height;
        document.documentElement.style.setProperty("--header", `${height}px`);
      }
    };
    update();
    const observer = new ResizeObserver(update);
    observer.observe(header);
    return () => observer.disconnect();
  }, []);
  return <header ref={ref} className={wide ? "mast is-wide" : "mast"}>{children}</header>;
}

const IS_PROD = process.env.NODE_ENV === "production";

// Opens the documentation search dialog; Provider binds Ctrl/⌘+K.
export function SearchButton({ label, children }: { label: string; children: ReactNode }) {
  const { setOpenSearch } = useSiteSearch();
  return (
    <button
      className="tool"
      type="button"
      data-search-open=""
      aria-label={label}
      onPointerEnter={IS_PROD ? preloadSearch : undefined}
      onPointerDown={preloadSearch}
      onFocus={IS_PROD ? preloadSearch : undefined}
      onClick={() => setOpenSearch(true)}
    >
      {children}
    </button>
  );
}

type Look = "light" | "dark";
const DARK = "(prefers-color-scheme: dark)";
const systemLook = (): Look => (matchMedia(DARK).matches ? "dark" : "light");
const onSystemLook = (changed: () => void) => {
  const media = matchMedia(DARK);
  media.addEventListener("change", changed);
  return () => media.removeEventListener("change", changed);
};

/*
 * Changes the theme with the new one spreading from the theme button in a
 * circle over the page (a view transition of the whole page). The header,
 * which keeps its own name in page transitions, joins the page for this one.
 * Without view transitions, with reduced motion, or when the page would look
 * the same, the theme simply changes.
 */
function revealTheme(apply: () => void, from: Element | null | undefined, before: Look, after: Look) {
  const root = document.documentElement;
  if (!from || before === after || !document.startViewTransition || matchMedia("(prefers-reduced-motion: reduce)").matches) {
    apply();
    return;
  }
  const box = from.getBoundingClientRect(),
    x = box.left + box.width / 2,
    y = box.top + box.height / 2;
  const radius = Math.hypot(Math.max(x, innerWidth - x), Math.max(y, innerHeight - y));
  root.classList.add("is-theme-change");
  const transition = document.startViewTransition(
    () =>
      // The theme is applied in an effect: the new picture is taken once the root shows it.
      new Promise<void>((done) => {
        const observer = new MutationObserver(() => {
          observer.disconnect();
          done();
        });
        observer.observe(root, { attributes: true, attributeFilter: ["class", "data-theme"] });
        setTimeout(() => {
          observer.disconnect();
          done();
        }, 300);
        apply();
      }),
  );
  transition.ready
    .then(() =>
      root.animate(
        { clipPath: [`circle(0px at ${x}px ${y}px)`, `circle(${radius}px at ${x}px ${y}px)`] },
        { duration: 520, easing: "cubic-bezier(0.2, 0.8, 0.2, 1)", pseudoElement: "::view-transition-new(root)" },
      ),
    )
    .catch(() => {});
  transition.finished.finally(() => root.classList.remove("is-theme-change"));
}

// One button that turns the page light or dark, its icon showing the look in
// use. Turning back to the system's own look follows the system again. The look
// is only known in the browser: the server and the hydrating render show light.
export function ThemeButton({ label, options }: { label: string; options: Record<Look, string> }) {
  const { theme, setTheme } = useSiteTheme();
  const system = useSyncExternalStore(onSystemLook, systemLook, (): Look => "light");
  const look = theme === "system" ? system : theme;
  // The icon turns over to the new look's once it is changed here (not when
  // the stored choice shows up after mount).
  const [turned, setTurned] = useState(false);
  const name = label + " · " + options[look];
  return (
    <button
      type="button"
      className="tool theme-button"
      aria-label={name}
      title={name}
      data-site-theme={look}
      onClick={(event) => {
        const next = look === "dark" ? "light" : "dark";
        setTurned(true);
        revealTheme(() => setTheme(next === system ? "system" : next), event.currentTarget, look, next);
      }}
    >
      <span key={look} className={"theme-icon" + (turned ? " is-turning" : "")}>
        <Icon name={look === "dark" ? "moon" : "sun"} size={16} />
      </span>
    </button>
  );
}

// The narrow-screen menu closes on a link, a press outside it or Escape.
export function MastMenu({ label, children }: { label: string; children: ReactNode }) {
  const ref = useRef<HTMLDetailsElement>(null);
  useEffect(() => {
    const menu = ref.current;
    if (!menu) return;
    const click = (event: MouseEvent) => {
      if (event.target instanceof Element && event.target.closest("a")) menu.open = false;
    };
    const press = (event: PointerEvent) => {
      if (menu.open && event.target instanceof Node && !menu.contains(event.target)) menu.open = false;
    };
    const key = (event: KeyboardEvent) => {
      if (event.key === "Escape" && menu.open) {
        menu.open = false;
        menu.querySelector("summary")?.focus();
      }
    };
    menu.addEventListener("click", click);
    document.addEventListener("pointerdown", press);
    document.addEventListener("keydown", key);
    return () => {
      menu.removeEventListener("click", click);
      document.removeEventListener("pointerdown", press);
      document.removeEventListener("keydown", key);
    };
  }, []);
  return (
    <details className="mast-menu" ref={ref}>
      <summary aria-label={label}>
        <Icon name="menu" size={18} />
      </summary>
      <nav className="mast-sheet" aria-label={label}>
        {children}
      </nav>
    </details>
  );
}
