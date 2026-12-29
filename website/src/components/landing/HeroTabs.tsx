"use client";
import dynamic from "next/dynamic";
import { useEffect, useRef, useState, type ComponentType, type KeyboardEvent } from "react";

// Fetched only by a page that shows it.
const HeroLive = dynamic(() => import("./HeroLive"));

export interface HeroShot {
  id: string;
  label: string;
  alt: string;
  light: string;
  dark: string;
  width: number;
  height: number;
  /** The working demo in place of a picture: its own menu moves between its pages. */
  live?: boolean;
}

// The restored app replica (LiveApp.tsx), fetched only in the browser once the
// window nears the screen; it holds still whenever its tab is not shown
// (replica/sight.ts). Until its code arrives the Localhost picture stands in,
// with a note that the demo is on its way.
function LiveTab({ shot, wait }: { shot: HeroShot; wait: string }) {
  const [near, setNear] = useState(false);
  const [App, setApp] = useState<ComponentType | null>(null);
  useEffect(() => {
    if (!near) return;
    let live = true;
    import("./LiveApp").then((module) => live && setApp(() => module.default));
    return () => {
      live = false;
    };
  }, [near]);
  const watch = (el: HTMLDivElement | null) => {
    if (!el || near) return;
    const observer = new IntersectionObserver(([entry]) => entry.isIntersecting && setNear(true), { rootMargin: "400px" });
    observer.observe(el);
    return () => observer.disconnect();
  };
  return (
    <div ref={watch} className="ld-live-slot" aria-busy={!App}>
      {App ? (
        <App />
      ) : (
        <div className="ld-live-wait">
          {(["light", "dark"] as const).map((theme) => (
            <img key={theme} data-shot={theme} src={shot[theme]} width={shot.width} height={shot.height} alt="" decoding="async" />
          ))}
          <span className="ld-live-note" role="status">
            <i aria-hidden="true" />
            {wait}
          </span>
        </div>
      )}
    </div>
  );
}

// The app's window with a tab per page: real captures, in the page's theme, or the live demo.
export function HeroTabs({ label, name, logo, shots, live, wait }: { label: string; name: string; logo: string; shots: HeroShot[]; live: boolean; wait: string }) {
  const [active, setActive] = useState(0);
  // A picture is fetched once its tab is first pointed at or opened.
  const [wanted, setWanted] = useState(() => new Set([0]));
  const list = useRef<HTMLDivElement>(null);
  const want = (index: number) => setWanted((all) => (all.has(index) ? all : new Set(all).add(index)));
  const open = (index: number) => {
    want(index);
    setActive(index);
  };
  const keys = (event: KeyboardEvent) => {
    const step = { ArrowRight: active + 1, ArrowLeft: active - 1, Home: 0, End: shots.length - 1 }[event.key];
    if (step === undefined) return;
    event.preventDefault();
    const next = (step + shots.length) % shots.length;
    open(next);
    list.current?.querySelectorAll<HTMLElement>('[role="tab"]')[next]?.focus();
  };
  return (
    <div className="ld-stage">
      <div className="ld-tabs" role="tablist" aria-label={label} ref={list} onKeyDown={keys}>
        {shots.map((shot, i) => (
          <button
            key={shot.id}
            type="button"
            role="tab"
            id={`shot-tab-${shot.id}`}
            aria-controls={live && i !== active ? undefined : `shot-${shot.id}`}
            aria-selected={i === active}
            tabIndex={i === active ? 0 : -1}
            onPointerEnter={() => want(i)}
            onFocus={() => want(i)}
            onClick={() => open(i)}
          >
            {shot.label}
          </button>
        ))}
      </div>
      <div className="ld-window">
        <div className="ld-window-bar" aria-hidden="true">
          <img src={logo} width="18" height="18" alt="" />
          <span>{name}</span>
          <svg className="ld-window-keys" width="86" height="12" viewBox="0 0 86 12" fill="none" stroke="currentColor">
            <path d="M1 6h10M38.5 1.5h9v9h-9zM75 1l10 10M85 1 75 11" />
          </svg>
        </div>
        <div className="ld-shots">
          {live && (
            <div id={`shot-${shots[active].id}`} role="tabpanel" aria-label={shots[active].alt} className="ld-shot" data-active="">
              <HeroLive page={shots[active].id} go={(id) => open(shots.findIndex((shot) => shot.id === id))} />
            </div>
          )}
          {!live && shots.map((shot, i) => (
            <div
              key={shot.id}
              id={`shot-${shot.id}`}
              role="tabpanel"
              aria-labelledby={`shot-tab-${shot.id}`}
              className="ld-shot"
              data-active={i === active || undefined}
              aria-hidden={i !== active}
            >
              {shot.live ? (
                <LiveTab shot={shot} wait={wait} />
              ) : (
                wanted.has(i) &&
                (["light", "dark"] as const).map((theme) => (
                  <img key={theme} data-shot={theme} src={shot[theme]} width={shot.width} height={shot.height} alt={shot.alt} loading={i === 0 ? "lazy" : "eager"} decoding="async" />
                ))
              )}
            </div>
          ))}
        </div>
      </div>
    </div>
  );
}
