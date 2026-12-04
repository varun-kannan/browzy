// Writes design/app-icon.svg: the same Orbit mark the app draws, scaled up
// onto the icon plate.
// Run: bun design/make-icon.ts && bunx tauri icon design/app-icon.svg
import { readFileSync, writeFileSync } from "node:fs";
import { LOGO_CENTER as C, logoRing } from "../src/lib/relief";

// The mark is drawn in a 120 unit box; the plate is 824px wide at (100, 100).
const SCALE = 824 / 120;
const { slats, torn } = logoRing();

// Reuse the app's paper patterns. They sit inside the scaled group, so shrink
// them back to a tile size that reads at icon size.
const textures = readFileSync(new URL("../src/lib/Textures.svelte", import.meta.url), "utf8");
const patterns = (textures.match(/<pattern[\s\S]*?<\/pattern>/g) ?? [])
  .map((p) => p.replace(/<!--[\s\S]*?-->/g, ""))
  .map((p) => p.replace('patternUnits="userSpaceOnUse"', 'patternUnits="userSpaceOnUse" patternTransform="scale(0.4)"'))
  .join("\n    ");
const gradients = (textures.match(/<radialGradient[\s\S]*?<\/radialGradient>/g) ?? []).join("\n    ");

const slatPaths = slats
  .map(
    (s) =>
      `<path d="${s.d}" fill="${s.side}" transform="translate(0 ${s.height})"/>` +
      `<path d="${s.d}" fill="${s.side}" transform="translate(0 ${s.height / 2})"/>` +
      `<path d="${s.d}" fill="${s.paint}"/>`,
  )
  .join("\n      ");
const chipRects = torn
  .map(
    (c) =>
      `<rect x="${c.x - c.w / 2}" y="${c.y - c.h / 2}" width="${c.w}" height="${c.h}" rx="${Math.min(c.w, c.h) / 2.5}" fill="${c.paint}" transform="rotate(${c.turn} ${c.x} ${c.y})"/>`,
  )
  .join("\n      ");

const svg = `<svg xmlns="http://www.w3.org/2000/svg" width="1024" height="1024" viewBox="0 0 1024 1024">
  <defs>
    <filter id="grain" x="0" y="0" width="100%" height="100%">
      <feTurbulence type="fractalNoise" baseFrequency="0.13" numOctaves="3" seed="4" stitchTiles="stitch"/>
      <feColorMatrix type="matrix" values="0 0 0 0 0.08  0 0 0 0 0.10  0 0 0 0 0.12  0 0 0 0.5 0"/>
    </filter>
    <filter id="lift" x="-30%" y="-30%" width="160%" height="170%">
      <feDropShadow dx="0.3" dy="1.6" stdDeviation="1.4" flood-color="#0B1A10" flood-opacity="0.45"/>
    </filter>
    <filter id="chip-lift" x="-40%" y="-40%" width="180%" height="200%">
      <feDropShadow dx="0.1" dy="0.35" stdDeviation="0.25" flood-color="#0B1A10" flood-opacity="0.55"/>
    </filter>
    <filter id="plate" x="-10%" y="-10%" width="120%" height="125%">
      <feDropShadow dx="0" dy="10" stdDeviation="12" flood-color="#000000" flood-opacity="0.3"/>
    </filter>
    <radialGradient id="pond" gradientUnits="userSpaceOnUse" cx="${C.x}" cy="${C.y}" r="24">
      <stop offset="0" stop-color="#2F6346"/>
      <stop offset="1" stop-color="#12301F"/>
    </radialGradient>
    ${patterns}
    ${gradients}
    <clipPath id="plateClip">
      <rect width="120" height="120" rx="27"/>
    </clipPath>
  </defs>
  <g filter="url(#plate)">
    <rect x="100" y="100" width="824" height="824" rx="186" fill="#C8CCB4"/>
  </g>
  <g transform="translate(100 100) scale(${SCALE})" clip-path="url(#plateClip)">
    <rect width="120" height="120" filter="url(#grain)" opacity="0.35"/>
    <circle cx="${C.x}" cy="${C.y}" r="24" fill="url(#pond)"/>
    <g filter="url(#lift)">
      ${slatPaths}
    </g>
    <g filter="url(#chip-lift)">
      ${chipRects}
    </g>
    <g fill="none" stroke="#C9A04A" stroke-width="0.8">
      <circle cx="${C.x}" cy="${C.y}" r="48"/>
      <circle cx="${C.x}" cy="${C.y}" r="68" stroke-dasharray="2 4"/>
    </g>
    <line x1="${C.x}" y1="${C.y}" x2="120" y2="${C.y}" stroke="#EDE7D2" stroke-width="0.6" stroke-dasharray="2 3"/>
    <line x1="${C.x}" y1="${C.y}" x2="81.2" y2="34.3" stroke="#EDE7D2" stroke-width="0.6" stroke-dasharray="2 3"/>
    <circle cx="82" cy="${C.y}" r="2.2" fill="#C9A04A"/>
    <ellipse cx="${C.x + 3}" cy="${C.y + 14}" rx="13" ry="3.5" fill="#0B1A10" opacity="0.45"/>
    <g filter="url(#lift)">
      <circle cx="${C.x}" cy="${C.y}" r="14" fill="url(#sphere)"/>
      <circle cx="88" cy="30" r="8" fill="url(#moon)"/>
    </g>
    <ellipse cx="${C.x - 5}" cy="${C.y - 6}" rx="4.5" ry="3" fill="#FFFFFF" opacity="0.55"/>
  </g>
</svg>
`;

writeFileSync(new URL("./app-icon.svg", import.meta.url), svg);
