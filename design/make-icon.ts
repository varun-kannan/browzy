// Writes design/app-icon.svg: the same mark the app draws, scaled up onto
// the icon canvas with room for the macOS icon margin.
// Run: bun design/make-icon.ts && bunx tauri icon design/app-icon.svg
import { writeFileSync } from "node:fs";
import { logoMarkup } from "../src/lib/logo";

const SCALE = 824 / 120;

const svg = `<svg xmlns="http://www.w3.org/2000/svg" width="1024" height="1024" viewBox="0 0 1024 1024">
  <defs>
    <filter id="plate-shadow" x="-10%" y="-10%" width="120%" height="125%">
      <feDropShadow dx="0" dy="10" stdDeviation="12" flood-color="#000000" flood-opacity="0.3"/>
    </filter>
  </defs>
  <g filter="url(#plate-shadow)">
    <rect x="100" y="100" width="824" height="824" rx="186" fill="#142838"/>
  </g>
  <g transform="translate(100 100) scale(${SCALE})">${logoMarkup("icon")}
  </g>
</svg>
`;

writeFileSync(new URL("./app-icon.svg", import.meta.url), svg);
