// The Browzy mark in a 120 unit box. A link, the ivory sphere, sits inside
// a tilted gold orbit; three browsers ride the orbit and one, the red one,
// is picked with a gold halo, the way the picker works. The orbit passes
// behind the sphere and in front of it, so the mark reads as a small 3D
// scene. Shared by the in-app logo and the icon script. The markup is a
// fixed string with no outside input; `id` only keeps ids unique on a page.

const C = { x: 60, y: 61 };
const TILT = -16;
const ORBITS = [
  { rx: 31, ry: 14 },
  { rx: 46, ry: 22 },
];

const round = (n: number) => Math.round(n * 100) / 100;

/** A point on an orbit at parameter `t` degrees; t in (0, 180) is the near half. */
function onOrbit(o: { rx: number; ry: number }, t: number) {
  const a = (t * Math.PI) / 180;
  const k = (TILT * Math.PI) / 180;
  const x = o.rx * Math.cos(a);
  const y = o.ry * Math.sin(a);
  return { x: round(C.x + x * Math.cos(k) - y * Math.sin(k)), y: round(C.y + x * Math.sin(k) + y * Math.cos(k)) };
}

/** The near half of an orbit as a path. */
function nearHalf(o: { rx: number; ry: number }): string {
  const a = onOrbit(o, 0);
  const b = onOrbit(o, 180);
  return `M${a.x} ${a.y} A${o.rx} ${o.ry} ${TILT} 0 1 ${b.x} ${b.y}`;
}

/** A whole orbit as a path, drawn first so the near half lies over it without seams. */
function whole(o: { rx: number; ry: number }): string {
  const a = onOrbit(o, 0);
  const b = onOrbit(o, 180);
  return `M${a.x} ${a.y} A${o.rx} ${o.ry} ${TILT} 0 1 ${b.x} ${b.y} A${o.rx} ${o.ry} ${TILT} 0 1 ${a.x} ${a.y}Z`;
}

type Ball = { x: number; y: number; r: number; paint: string };

/**
 * `detailed` adds the grain, the inner orbit and the far browsers' fine
 * shading. Below about 48px those turn to noise, so small logos keep the
 * outer orbit, bigger balls and a gold edge that lifts them off the navy
 * sidebar.
 */
export function logoMarkup(id: string, detailed = true): string {
  const u = (name: string) => `${id}-${name}`;
  const outer = ORBITS[1];
  const scale = detailed ? 1 : 1.25;

  // A lit ball: shaded body, light bouncing back from the navy below, and
  // a soft highlight up and to the left.
  const ball = (b: Ball) =>
    `<circle cx="${b.x}" cy="${b.y}" r="${b.r}" fill="url(#${u(b.paint)})" filter="url(#${u("lift")})"/>` +
    `<circle cx="${b.x}" cy="${b.y}" r="${b.r}" fill="url(#${u("rim")})"/>` +
    `<ellipse cx="${round(b.x - b.r * 0.34)}" cy="${round(b.y - b.r * 0.4)}" rx="${round(b.r * 0.34)}" ry="${round(b.r * 0.22)}" fill="url(#${u("spec")})"/>`;

  // A gold band seen edge-on: a dark underside, the gilt face, and a thin
  // catch of light along its top edge. The far half sits back in shadow.
  const band = (d: string, width: number, far: boolean) =>
    `<g opacity="${far ? 0.7 : 1}">` +
    `<path d="${d}" stroke="#5E4414" stroke-width="${width + 1.2}" transform="translate(0 1.2)"/>` +
    `<path d="${d}" stroke="url(#${u("gold")})" stroke-width="${width}"/>` +
    `<path d="${d}" stroke="#FFF3CF" stroke-opacity="0.65" stroke-width="${round(width * 0.25)}" transform="translate(0 ${round(-width * 0.28)})"/>` +
    `</g>`;
  const orbits = detailed ? ORBITS : [outer];
  const width = detailed ? 2.4 : 3.4;

  // Browsers on the outer orbit: two at the back, smaller with distance,
  // and the picked one at the front.
  const back = [
    { t: 200, r: 5.6, paint: "ocean" },
    { t: 285, r: 4.8, paint: "sage" },
  ].map(({ t, r, paint }) => ({ ...onOrbit(outer, t), r: round(r * scale), paint }));
  const picked = { ...onOrbit(outer, 52), r: round(9.5 * scale), paint: "red" };
  const sphere = { ...C, y: C.y - 1, r: round(18 * (detailed ? 1 : 1.1)), paint: "ivory" };

  const halo = picked.r + 3.2;
  const contact = (b: Ball, spread: number) =>
    `<ellipse cx="${b.x + 1}" cy="${round(b.y + b.r + 2.5)}" rx="${round(b.r * spread)}" ry="${round(b.r * 0.22)}" fill="#02070B" opacity="0.55" filter="url(#${u("soft")})"/>`;

  return `
  <defs>
    <radialGradient id="${u("tile")}" cx="38%" cy="30%" r="85%">
      <stop offset="0" stop-color="#26496A"/><stop offset="0.5" stop-color="#16304A"/><stop offset="1" stop-color="#091520"/>
    </radialGradient>
    <linearGradient id="${u("bevel")}" x1="0" y1="0" x2="0" y2="1">
      <stop offset="0" stop-color="#FFFFFF" stop-opacity="0.22"/>
      <stop offset="0.5" stop-color="#FFFFFF" stop-opacity="0"/>
      <stop offset="1" stop-color="#000000" stop-opacity="0.45"/>
    </linearGradient>
    <linearGradient id="${u("gold")}" gradientUnits="userSpaceOnUse" x1="0" y1="${C.y - 24}" x2="0" y2="${C.y + 24}">
      <stop offset="0" stop-color="#F3DA92"/><stop offset="0.45" stop-color="#C9A04A"/><stop offset="1" stop-color="#8C6A24"/>
    </linearGradient>
    <radialGradient id="${u("ivory")}" cx="38%" cy="32%" r="70%">
      <stop offset="0" stop-color="#FFFDF6"/><stop offset="0.55" stop-color="#EDE6D0"/><stop offset="1" stop-color="#9A8D69"/>
    </radialGradient>
    <radialGradient id="${u("red")}" cx="38%" cy="32%" r="70%">
      <stop offset="0" stop-color="#FF9A7E"/><stop offset="0.5" stop-color="#D9412B"/><stop offset="1" stop-color="#7E2214"/>
    </radialGradient>
    <radialGradient id="${u("ocean")}" cx="38%" cy="32%" r="70%">
      <stop offset="0" stop-color="#8DB6D6"/><stop offset="0.55" stop-color="#2D5F86"/><stop offset="1" stop-color="#132A3B"/>
    </radialGradient>
    <radialGradient id="${u("sage")}" cx="38%" cy="32%" r="70%">
      <stop offset="0" stop-color="#D2DFC9"/><stop offset="0.55" stop-color="#8FA58C"/><stop offset="1" stop-color="#3F5039"/>
    </radialGradient>
    <radialGradient id="${u("rim")}" cx="68%" cy="78%" r="55%">
      <stop offset="0.55" stop-color="#9EC3E6" stop-opacity="0"/><stop offset="1" stop-color="#9EC3E6" stop-opacity="0.35"/>
    </radialGradient>
    <radialGradient id="${u("spec")}">
      <stop offset="0" stop-color="#FFFFFF" stop-opacity="0.9"/><stop offset="1" stop-color="#FFFFFF" stop-opacity="0"/>
    </radialGradient>
    <radialGradient id="${u("glow")}">
      <stop offset="0.45" stop-color="#E8823A" stop-opacity="0.55"/><stop offset="1" stop-color="#E8823A" stop-opacity="0"/>
    </radialGradient>
    <clipPath id="${u("clip")}"><rect width="120" height="120" rx="27"/></clipPath>
    <filter id="${u("lift")}" x="-40%" y="-40%" width="180%" height="190%">
      <feDropShadow dx="0.6" dy="2.4" stdDeviation="1.8" flood-color="#02070B" flood-opacity="0.6"/>
    </filter>
    <filter id="${u("soft")}" x="-50%" y="-200%" width="200%" height="500%">
      <feGaussianBlur stdDeviation="1.4"/>
    </filter>
    <filter id="${u("grain")}" x="0" y="0" width="100%" height="100%">
      <feTurbulence type="fractalNoise" baseFrequency="0.9" numOctaves="2" seed="4" stitchTiles="stitch"/>
      <feColorMatrix type="matrix" values="0 0 0 0 0.9  0 0 0 0 0.85  0 0 0 0 0.7  0 0 0 0.08 0"/>
    </filter>
  </defs>
  <g clip-path="url(#${u("clip")})">
    <rect width="120" height="120" fill="url(#${u("tile")})"/>
    ${detailed ? `<rect width="120" height="120" filter="url(#${u("grain")})"/>` : ""}
    <g transform="translate(60 60) scale(${detailed ? 1.1 : 1.16}) translate(-60 -60)">
    <g fill="none" stroke-linecap="round">${orbits.map((o) => band(whole(o), width, true)).join("")}</g>
    ${back.map(ball).join("")}
    ${contact(sphere, 0.8)}
    ${ball(sphere)}
    <g fill="none" stroke-linecap="round">${orbits.map((o) => band(nearHalf(o), width, false)).join("")}</g>
    <circle cx="${picked.x}" cy="${picked.y}" r="${round(halo + 4)}" fill="url(#${u("glow")})"/>
    <circle cx="${picked.x}" cy="${picked.y}" r="${round(halo)}" fill="none" stroke="#F3DA92" stroke-width="${detailed ? 1.3 : 1.8}" filter="url(#${u("lift")})"/>
    ${ball(picked)}
    </g>
    <rect x="1" y="1" width="118" height="118" rx="26" fill="none" stroke="url(#${u("bevel")})" stroke-width="2"/>
    ${detailed ? "" : `<rect x="1.5" y="1.5" width="117" height="117" rx="25.5" fill="none" stroke="#C9A04A" stroke-opacity="0.6" stroke-width="3"/>`}
  </g>`;
}
