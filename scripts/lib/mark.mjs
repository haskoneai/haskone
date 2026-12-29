// Draws haskone's mark (since 2026-12-26; a dotted h on a dark tile before,
// which read too much like Argus's dotted chart): a white lowercase h with a
// wide, round arch on the swept tile, a square in the brand's gradient with
// one big round corner at the top right, as the earlier tile had, and small
// ones elsewhere. The avatar is the same tile with eyes and a mouth in place
// of the h. Pure: returns text; scripts/mark.mjs writes the
// files: the vector logo, a master per icon size and the 10 x 10 pattern of
// the h.

import { loadBrand } from "./brand.mjs";

// The gradient, from the top left to the foot right
// (brands/haskone/brand.json "logoColors").
export const COLORS = loadBrand("haskone").logoColors;

// On a 100 x 100 grid: the h (a stem, and a wide arch from its middle into
// a shorter leg, echoing the tile's big corner) and the swept tile it sits on.
export const ICON_H = "M36 24V74M36 52Q36 36 52 36Q66 36 66 52V74";
export const TILE = "M17 6H59A35 35 0 0 1 94 41V83A11 11 0 0 1 83 94H17A11 11 0 0 1 6 83V17A11 11 0 0 1 17 6Z";

// The icon h's stroke for each size, thicker where few pixels are left.
export const STROKES = { 16: 13, 20: 12, 24: 11.5, 30: 11, 32: 11, 36: 10.5, 40: 10.5, 42: 10, 48: 10 };
export const SIZES = Object.keys(STROKES).map(Number);

const gradient = (attributes) => `  <defs>
    <linearGradient id="mark" ${attributes}>
      <stop offset="0" stop-color="${COLORS.tileTop}"/>
      <stop offset="1" stop-color="${COLORS.tileFoot}"/>
    </linearGradient>
  </defs>
`;

function svg(size, stroke, title) {
  const named = title ? ` role="img" aria-labelledby="t"` : "";
  return `<svg xmlns="http://www.w3.org/2000/svg" width="${size}" height="${size}" viewBox="0 0 100 100"${named}>
${title ? `  <title id="t">${title}</title>\n` : ""}${gradient('x1="0" y1="0" x2="1" y2="1"')}  <path d="${TILE}" fill="url(#mark)"/>
  <path d="${ICON_H}" fill="none" stroke="#fff" stroke-width="${stroke}" stroke-linecap="round" stroke-linejoin="round"/>
</svg>
`;
}

export const vector = () => svg(1024, 10, "haskone");
export const master = (size) => svg(size, STROKES[size]);

// A 10 x 10 dot pattern of the h (dots.txt, the brand crate's DOTS).
export const DOTS = [
  ".##.......",
  ".##.......",
  ".##.......",
  ".##.......",
  ".#######..",
  ".##....##.",
  ".##....##.",
  ".##....##.",
  ".##....##.",
  ".##....##.",
];
