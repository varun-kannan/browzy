// Writes design/tray-icon.svg: the ribbon mark's outline as a one-colour
// template image for the macOS menu bar, which tints it to suit a light or
// dark bar. The shape comes straight from design/logo-mark.png's
// transparency, so it always matches the logo.
// Run: bun design/make-tray-icon.ts && bunx tauri icon design/tray-icon.svg -o <dir> -p 64
import { readFileSync, writeFileSync } from "node:fs";

const mark = readFileSync(new URL("./logo-mark.png", import.meta.url)).toString("base64");

// The mark fills about 70% of its image, so the view is cropped to it.
const svg = `<svg xmlns="http://www.w3.org/2000/svg" width="64" height="64" viewBox="190 150 940 940">
  <defs>
    <filter id="solid"><feColorMatrix type="matrix" values="0 0 0 0 0  0 0 0 0 0  0 0 0 0 0  0 0 0 1 0"/></filter>
  </defs>
  <image width="1254" height="1254" href="data:image/png;base64,${mark}" filter="url(#solid)"/>
</svg>
`;

writeFileSync(new URL("./tray-icon.svg", import.meta.url), svg);
