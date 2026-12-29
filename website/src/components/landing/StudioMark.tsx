"use client";
import { useEffect, useId, useState } from "react";
import { TILE, tint } from "./Avatar";

/*
 * haskone Studio's mark: hask's swept tile and its time-of-day gradient, with
 * code in place of the face. The brackets of "</>" stay; the slash draws in,
 * gives way to three lines of code typed between the brackets, and comes back.
 * The motion is CSS (pages.css, .studio-mark), so it stays still with reduced
 * motion and costs no script per frame. Lengths are on the mark's 100 × 100 grid.
 */
export function StudioMark() {
  const [colors, setColors] = useState<[string, string] | null>(null);
  const gradient = `studio-${useId().replace(/[^a-zA-Z0-9_-]/g, "")}`;

  // The time of day's colours, as hask has them, read again every few minutes.
  useEffect(() => {
    const read = () => {
      const now = new Date();
      setColors(tint(now.getHours() + now.getMinutes() / 60));
    };
    read();
    const timer = setInterval(read, 5 * 60 * 1000);
    return () => clearInterval(timer);
  }, []);

  return (
    <svg className="studio-mark" viewBox="0 0 100 100" width="100%" height="100%" aria-hidden="true" focusable="false">
      <defs>
        <linearGradient id={gradient} x1="0" y1="0" x2="1" y2="1">
          <stop offset="0" style={{ stopColor: colors?.[0] ?? "var(--brand-tile-top)" }} />
          <stop offset="1" style={{ stopColor: colors?.[1] ?? "var(--brand-tile-foot)" }} />
        </linearGradient>
      </defs>
      <path d={TILE} fill={`url(#${gradient})`} />
      <g fill="none" stroke="#fff" strokeLinecap="round" strokeLinejoin="round">
        <path className="studio-left" d="M31 37L18 50L31 63" strokeWidth={7} />
        <path className="studio-right" d="M69 37L82 50L69 63" strokeWidth={7} />
        <path className="studio-slash" d="M56 34L44 66" strokeWidth={7} pathLength={1} />
        <g className="studio-code" strokeWidth={4.5}>
          <path d="M39 41H58" pathLength={1} />
          <path d="M44 50H61" pathLength={1} />
          <path d="M39 59H52" pathLength={1} />
        </g>
      </g>
    </svg>
  );
}
