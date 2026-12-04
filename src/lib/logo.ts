// The Browzy mark in a 120 unit box: a simplified copy of the Home header.
// A raised half ring of our papers rises over a navy pond, with a gold orbit
// and a red moon, behind wave hills with the sphere resting on the crest,
// all on sand. Shared by the in-app logo and the icon script. The markup is
// a fixed string with no outside input; `id` only keeps ids unique on a page.
import { PAPERS, chips, relief, stack } from "./relief";

const CX = 60;
const HORIZON = 78;
const POND = 20;

// Patterns are too fine to read below about 48px, so small logos use each
// paper's main colour instead.
const PLAIN: Record<string, string> = {
  leaves: "#D9412B",
  ticks: "#C9A04A",
  waves: "#2D5F86",
  "deep-waves": "#1C3F5C",
};

function patterns(id: string): string {
  const p = (name: string) => `${id}-${name}`;
  // Tiles are scaled down so the motifs keep their size against the mark.
  const t = 'patternUnits="userSpaceOnUse" patternTransform="scale(0.32)"';
  return `
    <pattern id="${p("waves")}" width="28" height="14" ${t}>
      <rect width="28" height="14" fill="#2D5F86"/>
      <g fill="none" stroke="#C9A04A" stroke-width="1.1" opacity="0.85">
        <path d="M0 14 A14 14 0 0 1 28 14"/><path d="M5 14 A9 9 0 0 1 23 14"/><path d="M10 14 A4 4 0 0 1 18 14"/>
        <path d="M-14 7 A14 14 0 0 1 14 7"/><path d="M14 7 A14 14 0 0 1 42 7"/>
      </g>
    </pattern>
    <pattern id="${p("deep-waves")}" width="28" height="14" ${t}>
      <rect width="28" height="14" fill="#1C3F5C"/>
      <g fill="none" stroke="#3E6E94" stroke-width="1.1">
        <path d="M0 14 A14 14 0 0 1 28 14"/><path d="M7 14 A7 7 0 0 1 21 14"/>
        <path d="M-14 7 A14 14 0 0 1 14 7"/><path d="M14 7 A14 14 0 0 1 42 7"/>
      </g>
    </pattern>
    <pattern id="${p("ticks")}" width="6" height="14" ${t}>
      <rect width="6" height="14" fill="#C9A04A"/><rect width="1.4" height="14" fill="#8C6A24"/>
    </pattern>
    <pattern id="${p("leaves")}" width="22" height="22" ${t}>
      <rect width="22" height="22" fill="#D9412B"/>
      <path d="M4 18 C4 10 10 6 16 4 C14 10 10 16 4 18Z" fill="#B3301E"/>
      <circle cx="17" cy="16" r="1.8" fill="#E8823A"/>
    </pattern>`;
}

export function logoMarkup(id: string, detailed = true): string {
  const u = (name: string) => `${id}-${name}`;
  const paint = (fill: string) =>
    fill.replace(/url\(#([\w-]+)\)/, (_, name: string) => (detailed ? `url(#${u(name)})` : PLAIN[name]));

  const bands = stack(POND, PAPERS.map((paper) => ({ ...paper, width: 5 })));
  const outer = POND + 5 * bands.length;
  const slats = relief({ cx: CX, cy: HORIZON, bands, from: 180, to: 360, step: 9, minHeight: 1.6, maxHeight: 3.8, seed: 7 })
    .map(
      (s) =>
        `<path d="${s.d}" fill="${s.side}" transform="translate(0 ${s.height})"/>` +
        `<path d="${s.d}" fill="${s.side}" transform="translate(0 ${s.height / 2})"/>` +
        `<path d="${s.d}" fill="${paint(s.paint)}"/>` +
        `<path d="${s.d}" fill="url(#${u("sheen")})"/>`,
    )
    .join("");
  const torn = detailed
    ? chips({
        cx: CX,
        cy: HORIZON,
        edge: outer,
        from: 182,
        to: 358,
        count: 46,
        spread: 12,
        size: 1.8,
        near: ["url(#waves)", "#8FA58C"],
        far: ["url(#waves)", "#8FA58C", "#E8823A"],
        seed: 13,
      })
        .map(
          (c) =>
            `<rect x="${c.x - c.w / 2}" y="${c.y - c.h / 2}" width="${c.w}" height="${c.h}" rx="0.5" fill="${paint(c.paint)}" transform="rotate(${c.turn} ${c.x} ${c.y})"/>`,
        )
        .join("")
    : "";
  // Each hill is a sheet of card: a darker edge below its face, the face,
  // and a light catch along the top edge.
  const hill = (d: string, fill: string, edge: string, depth: number) =>
    `<g filter="url(#${u("stack")})">` +
    `<path d="${d}" fill="${edge}" transform="translate(0 ${depth})"/>` +
    `<path d="${d}" fill="${fill}"/>` +
    `<path d="${d}" fill="url(#${u("shade")})"/>` +
    `<path d="${d.split(" V")[0].replace(/Z$/, "")}" fill="none" stroke="#FFFFFF" stroke-opacity="0.35" stroke-width="0.7" transform="translate(0 0.4)"/>` +
    `</g>`;
  const orbit = 53;
  const moonAngle = (-42 * Math.PI) / 180;
  const moon = { x: CX + orbit * Math.cos(moonAngle), y: HORIZON + orbit * Math.sin(moonAngle) };

  return `
  <defs>
    ${detailed ? patterns(id) : ""}
    <radialGradient id="${u("pond")}" cx="50%" cy="100%" r="100%">
      <stop offset="0" stop-color="#21405A"/><stop offset="0.65" stop-color="#132A3B"/><stop offset="1" stop-color="#091722"/>
    </radialGradient>
    <radialGradient id="${u("sphere")}" cx="36%" cy="32%" r="72%">
      <stop offset="0" stop-color="#FFFCF2"/><stop offset="0.6" stop-color="#ECE5CF"/><stop offset="1" stop-color="#A89C7A"/>
    </radialGradient>
    <radialGradient id="${u("moon")}" cx="35%" cy="30%" r="75%">
      <stop offset="0" stop-color="#F58A70"/><stop offset="1" stop-color="#A92F1C"/>
    </radialGradient>
    <clipPath id="${u("clip")}"><rect width="120" height="120" rx="27"/></clipPath>
    <filter id="${u("lift")}" x="-20%" y="-20%" width="140%" height="160%">
      <feDropShadow dx="0" dy="1.6" stdDeviation="1.3" flood-color="#0A1620" flood-opacity="0.55"/>
    </filter>
    <filter id="${u("stack")}" x="-10%" y="-30%" width="120%" height="160%">
      <feDropShadow dx="0" dy="-1.2" stdDeviation="1.6" flood-color="#0A1620" flood-opacity="0.45"/>
    </filter>
    <linearGradient id="${u("sheen")}" gradientUnits="userSpaceOnUse" x1="0" y1="${HORIZON - 50}" x2="0" y2="${HORIZON}">
      <stop offset="0" stop-color="#FFFFFF" stop-opacity="0.22"/>
      <stop offset="1" stop-color="#000000" stop-opacity="0.18"/>
    </linearGradient>
    <linearGradient id="${u("shade")}" x1="0" y1="0" x2="0" y2="1">
      <stop offset="0" stop-color="#FFFFFF" stop-opacity="0.12"/>
      <stop offset="0.35" stop-color="#FFFFFF" stop-opacity="0"/>
      <stop offset="1" stop-color="#000000" stop-opacity="0.3"/>
    </linearGradient>
    <radialGradient id="${u("vignette")}" cx="45%" cy="30%" r="85%">
      <stop offset="0.5" stop-color="#000000" stop-opacity="0"/>
      <stop offset="1" stop-color="#3A3420" stop-opacity="0.35"/>
    </radialGradient>
    <filter id="${u("grain")}" x="0" y="0" width="100%" height="100%">
      <feTurbulence type="fractalNoise" baseFrequency="0.9" numOctaves="2" seed="4" stitchTiles="stitch"/>
      <feColorMatrix type="matrix" values="0 0 0 0 0.08  0 0 0 0 0.10  0 0 0 0 0.12  0 0 0 0.14 0"/>
    </filter>
  </defs>
  <g clip-path="url(#${u("clip")})">
    <rect width="120" height="120" fill="#DCD8C4"/>
    ${detailed ? `<rect width="120" height="120" filter="url(#${u("grain")})"/>` : ""}
    <rect width="120" height="120" fill="url(#${u("vignette")})"/>
    <path d="M${CX - orbit} ${HORIZON} A${orbit} ${orbit} 0 0 1 ${CX + orbit} ${HORIZON}" fill="none" stroke="#C9A04A" stroke-width="${detailed ? 0.8 : 1.6}"/>
    <g filter="url(#${u("lift")})">${slats}</g>
    ${torn ? `<g filter="url(#${u("lift")})">${torn}</g>` : ""}
    <path d="M${CX - POND} ${HORIZON} A${POND} ${POND} 0 0 1 ${CX + POND} ${HORIZON}Z" fill="url(#${u("pond")})"/>
    <path d="M${CX - POND} ${HORIZON} A${POND} ${POND} 0 0 1 ${CX + POND} ${HORIZON}" fill="none" stroke="#03080C" stroke-opacity="0.6" stroke-width="2.4" transform="translate(0 1.2)"/>
    <path d="M${CX - POND} ${HORIZON} A${POND} ${POND} 0 0 1 ${CX + POND} ${HORIZON}" fill="none" stroke="#C9A04A" stroke-width="0.8"/>
    <circle cx="${moon.x}" cy="${moon.y}" r="${detailed ? 5 : 6.5}" fill="url(#${u("moon")})" filter="url(#${u("lift")})"/>
    ${hill("M0 80 C22 72 40 79 60 77 C82 75 100 70 120 74 V120 H0Z", paint("url(#deep-waves)"), "#0E2234", 2.4)}
    ${hill("M0 90 C24 84 44 92 66 88 C86 84 104 87 120 84 V120 H0Z", paint("url(#waves)"), "#183A55", 2.4)}
    ${hill("M58 120 C63 101 74 95 88 97 C99 99 105 106 109 120Z", paint("url(#leaves)"), "#7E2214", 2.2)}
    ${hill("M0 111 C30 107 60 112 90 109 C104 107 112 109 120 108 V120 H0Z", "#8FA58C", "#55684F", 2)}
    <ellipse cx="${CX + 2}" cy="${HORIZON + 5.5}" rx="9" ry="2.4" fill="#050C12" opacity="0.5"/>
    <circle cx="${CX}" cy="${HORIZON - 3}" r="${detailed ? 9 : 11}" fill="url(#${u("sphere")})" filter="url(#${u("lift")})"/>
    <ellipse cx="${CX - 3}" cy="${HORIZON - 7}" rx="3" ry="1.9" fill="#FFFFFF" opacity="0.55"/>
  </g>`;
}
