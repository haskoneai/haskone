"use client";
import { useEffect, useId, useRef, useState, useSyncExternalStore } from "react";
import { brand } from "@/lib/brand";

/*
 * hask, the assistant: haskone's mark (the swept tile with its h,
 * scripts/lib/mark.mjs) come alive, as the app draws it
 * (src-gpui/src/frontend/face.rs). With `intro`, it first tells what haskone
 * is: three bars rise like live readings, the middle one falls while the
 * arch joins the other two into the h, and the h turns into the face. The
 * face looks toward the pointer, blinks and changes mood; while it "writes",
 * three dots type where the mouth was. Its gradient follows the time of day
 * (brand.json "logoColors"). It is drawn on the server as the still mark or
 * face, moves only while on screen, and stays still with reduced motion.
 * Lengths are on the mark's 100 × 100 grid.
 */

type Look = {
  /** Where the eyes look, from the middle. */
  x: number;
  y: number;
  /** The eyes' radii, left and right. */
  left: number;
  right: number;
  /** 0: round eyes; 1: the arcs of a smile. */
  glad: number;
  /** How far the mouth curves down at its middle; below zero, a pout. */
  smile: number;
  /** How wide the mouth is, from its middle. */
  mouth: number;
  /** 0: a mouth; 1: three dots typing in its place. */
  typing: number;
};

const CALM: Look = { x: 0, y: 0, left: 7, right: 7, glad: 0, smile: 4, mouth: 7, typing: 0 };
const HAPPY: Look = { ...CALM, glad: 1, smile: 10, mouth: 10 };
const CURIOUS: Look = { ...CALM, x: 3, y: -2, left: 8, right: 5.5, smile: -1, mouth: 3 };
const WRITING: Look = { ...CALM, x: 4, y: -4, left: 6, right: 6, typing: 1 };

/** The moods in turn, with their seconds. */
const schedules = {
  headline: [
    [CALM, 6.8],
    [HAPPY, 3.2],
    [CALM, 7.4],
    [CURIOUS, 3.6],
  ],
  statement: [
    [CALM, 3],
    [WRITING, 4.6],
    [HAPPY, 3.2],
    [CALM, 5],
    [CURIOUS, 3.4],
  ],
  closing: [
    [CURIOUS, 4.2],
    [CALM, 6.4],
    [HAPPY, 4.2],
    [CALM, 6.4],
  ],
} satisfies Record<string, [Look, number][]>;

type Schedule = keyof typeof schedules;

/** The swept tile: one big round corner at the top right, small ones elsewhere. */
export const TILE = "M17 6H59A35 35 0 0 1 94 41V83A11 11 0 0 1 83 94H17A11 11 0 0 1 6 83V17A11 11 0 0 1 17 6Z";
/** The h's arch, from the stem's middle over to the leg's top. */
const ARCH = "M36 52Q36 36 52 36Q66 36 66 52";
/** Its length, near enough, for drawing it a share at a time. */
const ARCH_LENGTH = 47;

/** How much of each part of the mark shows, each from 0 to 1. */
type Parts = { bars: number; bend: number; face: number };
const MARK: Parts = { bars: 1, bend: 1, face: 0 };
const FACE: Parts = { bars: 1, bend: 1, face: 1 };

/** When the intro's parts start and end, in seconds; the face lives after. */
const BARS_UP = [0, 0.8];
const BEND = [0.85, 1.5];
const FACE_IN = [2, 2.5];
const ease = (t: number) => 1 - (1 - t) ** 3;
const intro = (time: number): Parts => {
  const part = ([from, to]: number[]) => ease(Math.max(0, Math.min(1, (time - from) / (to - from))));
  return { bars: part(BARS_UP), bend: part(BEND), face: part(FACE_IN) };
};

const mood = (steps: [Look, number][], time: number): Look => {
  let left = time % steps.reduce((sum, [, seconds]) => sum + seconds, 0);
  for (const [look, seconds] of steps) {
    if (left < seconds) return look;
    left -= seconds;
  }
  return CALM;
};

const eased = (from: Look, to: Look, part: number): Look => {
  const mix = (key: keyof Look) => from[key] + (to[key] - from[key]) * part;
  return {
    x: mix("x"),
    y: mix("y"),
    left: mix("left"),
    right: mix("right"),
    glad: mix("glad"),
    smile: mix("smile"),
    mouth: mix("mouth"),
    typing: mix("typing"),
  };
};

/** How far the lids are open: a blink every few seconds, never evenly. */
const blink = (time: number) => {
  const every = 3.4;
  const lasts = 0.16;
  const turn = Math.floor(time / every);
  const start = turn * every + 1.2 + Math.abs(Math.sin(turn * 12.9898)) * 1.8;
  const part = (time - start) / lasts;
  if (part < 0 || part > 1) return 1;
  // Shut fast, open a little slower.
  return part < 0.45 ? 1 - part / 0.45 : (part - 0.45) / 0.55;
};

/** The gradient at `hour`, blended between the brand's dawn, day, dusk and night. */
export const tint = (hour: number): [string, string] => {
  const c = brand.logoColors;
  const day: [string, string] = [c.tileTop, c.tileFoot];
  const dawn: [string, string] = [c.dawnTop ?? c.tileTop, c.dawnFoot ?? c.tileFoot];
  const dusk: [string, string] = [c.duskTop ?? c.tileTop, c.duskFoot ?? c.tileFoot];
  const night: [string, string] = [c.nightTop ?? c.tileTop, c.nightFoot ?? c.tileFoot];
  const keys: [number, [string, string]][] = [
    [0, night],
    [5, night],
    [7, dawn],
    [9, day],
    [17, day],
    [19, dusk],
    [21, night],
    [24, night],
  ];
  const mix = (a: string, b: string, share: number) => {
    const at = (text: string, i: number) => parseInt(text.slice(1 + i * 2, 3 + i * 2), 16);
    const channel = (i: number) =>
      Math.round(at(a, i) + (at(b, i) - at(a, i)) * share)
        .toString(16)
        .padStart(2, "0");
    return `#${channel(0)}${channel(1)}${channel(2)}`;
  };
  for (let i = 0; i < keys.length - 1; i++) {
    const [[from, a], [to, b]] = [keys[i], keys[i + 1]];
    if (hour >= from && hour <= to) {
      const share = (hour - from) / (to - from);
      return [mix(a[0], b[0], share), mix(a[1], b[1], share)];
    }
  }
  return night;
};

type Picture = { look: Look; parts: Parts; lid: number; breath: number; time: number };

const motionQuery = "(prefers-reduced-motion: reduce)";
const useReducedMotion = () =>
  useSyncExternalStore(
    (changed) => {
      const query = matchMedia(motionQuery);
      query.addEventListener("change", changed);
      return () => query.removeEventListener("change", changed);
    },
    () => matchMedia(motionQuery).matches,
    () => true,
  );

/**
 * `intro` plays the bars, the h and then the face the first time it shows;
 * `outline` draws the tile's edge and features in the text colour, for quiet
 * places.
 */
export function Avatar({ schedule, intro: plays = false, outline = false }: { schedule: Schedule; intro?: boolean; outline?: boolean }) {
  const steps: [Look, number][] = schedules[schedule];
  const live = !useReducedMotion();
  const svgRef = useRef<SVGSVGElement>(null);
  // Before it moves: the still mark for an intro, else the face.
  const rest: Picture = { look: CALM, parts: plays && live ? MARK : FACE, lid: 1, breath: 0, time: 0 };
  const [picture, setPicture] = useState<Picture | null>(null);
  const [colors, setColors] = useState<[string, string] | null>(null);
  const gradient = `hask-${useId().replace(/[^a-zA-Z0-9_-]/g, "")}`;

  // The time of day's colours, read in the browser and again every few minutes.
  useEffect(() => {
    const read = () => {
      const now = new Date();
      setColors(tint(now.getHours() + now.getMinutes() / 60));
    };
    read();
    const timer = setInterval(read, 5 * 60 * 1000);
    return () => clearInterval(timer);
  }, []);

  useEffect(() => {
    const svg = svgRef.current;
    if (!live || !svg) return;
    let raf = 0;
    let onScreen = false;
    let pointer: { x: number; y: number } | null = null;
    // Set when it first shows: the intro starts there.
    let born: number | null = null;
    let last = 0;
    let look = CALM;

    const tick = () => {
      raf = requestAnimationFrame(tick);
      const now = performance.now() / 1000;
      born ??= now;
      let time = now - born;
      let parts = FACE;
      if (plays) {
        parts = intro(time);
        // The face's own clock starts once it shows.
        time -= FACE_IN[1];
      }
      const wander = (period: number, seed: number) => Math.sin((time / period) * 2 * Math.PI + seed);
      let to = mood(steps, Math.max(time, 0));
      if (pointer && to.typing < 0.5) {
        // Toward the pointer, as a share of the half viewport.
        const box = svg.getBoundingClientRect();
        const part = (at: number, middle: number, whole: number) =>
          Math.max(-1, Math.min(1, (at - middle) / Math.max(whole / 2, 1)));
        to = {
          ...to,
          x: part(pointer.x, box.left + box.width / 2, innerWidth) * 5,
          y: part(pointer.y, box.top + box.height / 2, innerHeight) * 4,
        };
      } else {
        to = { ...to, x: to.x + wander(11.3, 0.4) * 1.5, y: to.y + wander(9.1, 1.3) };
      }
      // The time since the last picture, short after a pause.
      const step = Math.min(now - last, 0.1);
      last = now;
      look = eased(look, to, 1 - Math.exp(-step * 8));
      setPicture({
        look,
        parts,
        lid: parts.face > 0.5 ? blink(Math.max(time, 0)) : 1,
        breath: wander(3.4, 0) * parts.face,
        time,
      });
    };
    const run = () => {
      if (raf || !onScreen || document.hidden) return;
      last = performance.now() / 1000;
      raf = requestAnimationFrame(tick);
    };
    const stop = () => {
      cancelAnimationFrame(raf);
      raf = 0;
    };
    const visibility = () => (document.hidden ? stop() : run());
    const move = (event: PointerEvent) => {
      pointer = { x: event.clientX, y: event.clientY };
    };
    const leave = () => {
      pointer = null;
    };
    const observer = new IntersectionObserver((entries) => {
      onScreen = entries.at(-1)!.isIntersecting;
      if (onScreen) run();
      else stop();
    });
    observer.observe(svg);
    document.addEventListener("visibilitychange", visibility);
    addEventListener("pointermove", move, { passive: true });
    document.documentElement.addEventListener("pointerleave", leave);
    addEventListener("blur", leave);
    return () => {
      stop();
      observer.disconnect();
      document.removeEventListener("visibilitychange", visibility);
      removeEventListener("pointermove", move);
      document.documentElement.removeEventListener("pointerleave", leave);
      removeEventListener("blur", leave);
    };
  }, [live, plays, steps]);

  const { look, parts, lid, breath, time } = (live && picture) || rest;
  const ink = outline ? "currentColor" : "#fff";
  // The tile breathes from its foot.
  const tall = 1 + breath * 0.012;
  const { x: ex, y: ey } = look;
  const round = 1 - look.glad;
  const my = 60 + ey * 0.5;
  const mx = 50 + ex * 0.5;
  const mark = 1 - parts.face;
  // The bars: the outer two rise into the stem and the leg; the middle one
  // rises, then falls as the arch is drawn.
  const rise = (delay: number) => Math.max(0, Math.min(1, (parts.bars - delay) / (1 - delay)));
  const middle = Math.min(74, 44 + 30 * (1 - rise(0.15)) + 30 * parts.bend);
  const bars: [number, number][] = [
    [36, 74 - 50 * rise(0)],
    [51, middle],
    [66, 74 - 22 * rise(0.3)],
  ];

  return (
    <svg ref={svgRef} viewBox="0 0 100 100" width="100%" height="100%" aria-hidden="true" focusable="false">
      {!outline && (
        <defs>
          <linearGradient id={gradient} x1="0" y1="0" x2="1" y2="1">
            <stop offset="0" style={{ stopColor: colors?.[0] ?? "var(--brand-tile-top)" }} />
            <stop offset="1" style={{ stopColor: colors?.[1] ?? "var(--brand-tile-foot)" }} />
          </linearGradient>
        </defs>
      )}
      <g transform={`translate(0 ${94 * (1 - tall)}) scale(1 ${tall})`} strokeLinecap="round" strokeLinejoin="round">
        <path
          d={TILE}
          fill={outline ? "none" : `url(#${gradient})`}
          stroke={outline ? "currentColor" : "none"}
          strokeWidth={outline ? 2.5 : 0}
        />
        {mark > 0.01 && (
          <g fill="none" stroke={ink} strokeWidth={10} opacity={mark}>
            {bars.map(([x, top]) => (74 - top > 0.5 ? <path key={x} d={`M${x} 74V${top}`} /> : null))}
            {parts.bend > 0.01 && (
              <path d={ARCH} strokeDasharray={`${ARCH_LENGTH * parts.bend} ${ARCH_LENGTH}`} />
            )}
          </g>
        )}
        {parts.face > 0.01 && (
          <g opacity={parts.face}>
            {(
              [
                [37 + ex, look.left],
                [63 + ex, look.right],
              ] as const
            ).map(([cx, r], index) => {
              const cy = 44 + ey;
              const w = r * 2 * Math.max(round, 0.35);
              const h = Math.max(r * 2 * round * (0.08 + 0.92 * lid), 1.6);
              const lift = 6 * look.glad;
              return (
                <g key={index}>
                  {round > 0.02 && (
                    <rect x={cx - w / 2} y={cy - h / 2} width={w} height={h} rx={Math.min(w, h) / 2} fill={ink} />
                  )}
                  {look.glad > 0.02 && (
                    <path
                      d={`M${cx - 7} ${cy + 2}Q${cx} ${cy + 2 - lift * 1.6} ${cx + 7} ${cy + 2}`}
                      fill="none"
                      stroke={ink}
                      strokeWidth={4.5 * Math.max(look.glad, 0.4)}
                      opacity={Math.min(look.glad, 1)}
                    />
                  )}
                </g>
              );
            })}
            {look.typing < 0.98 && (
              <path
                d={`M${mx - look.mouth} ${my}Q${mx} ${my + look.smile} ${mx + look.mouth} ${my}`}
                fill="none"
                stroke={ink}
                strokeWidth={4}
                opacity={1 - look.typing}
              />
            )}
            {look.typing > 0.02 &&
              [0, 1, 2].map((dot) => {
                const phase = (((time * 1.6 - dot * 0.18) % 1) + 1) % 1;
                const hop = phase < 0.35 ? Math.sin((phase / 0.35) * Math.PI) : 0;
                return (
                  <circle
                    key={dot}
                    cx={38 + dot * 12}
                    cy={my + 1 - hop * 3.5}
                    r={3.6}
                    fill={ink}
                    opacity={look.typing * (0.55 + 0.45 * hop)}
                  />
                );
              })}
          </g>
        )}
      </g>
    </svg>
  );
}
