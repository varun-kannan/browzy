// The Browzy logo in a 120 unit box: the ribbon mark (a PNG) on a dark teal
// tile dressed with the home header's textures: paper grain, a gold orbit
// with the red moon, and the two bands of wave scales. Filters give the
// ribbon its paper grain, light along its folds and a shadow on the tile, so
// it reads as cut paper standing off the surface. Shared by the sidebar logo
// and the icon script. `href` is the mark's URL or a data URI; the markup is
// otherwise a fixed string, and `id` only keeps ids unique on a page.

/** Where the mark sits: a little right of centre and high, as in the artwork. */
const MARK = { x: 7.3, y: 1.2, size: 109.2 };

/**
 * `detailed` adds the grain, the wave scales and the light on the ribbon.
 * Below about 48px those turn to noise, so small logos keep flat wave bands
 * and the shadow.
 */
export function logoMarkup(id: string, href: string, detailed = true): string {
  const u = (name: string) => `${id}-${name}`;
  const front = "M-4 101 C18 94 38 106 62 100 S100 92 124 98 V124 H-4Z";
  const back = "M-4 92 C20 84 44 95 66 89 S104 82 124 88 V124 H-4Z";

  // The header's wave scales, drawn at a third of their size.
  const scales = (name: string, fill: string, line: string, rings: number[]) =>
    `<pattern id="${u(name)}" width="28" height="14" patternUnits="userSpaceOnUse" patternTransform="scale(0.32)">` +
    `<rect width="28" height="14" fill="${fill}"/><g fill="none" stroke="${line}" stroke-width="0.9">` +
    rings.map((r) => `<path d="M${14 - r} 14 A${r} ${r} 0 0 1 ${14 + r} 14"/>`).join("") +
    `<path d="M-14 7 A14 14 0 0 1 14 7"/><path d="M14 7 A14 14 0 0 1 42 7"/></g></pattern>`;

  return `
  <defs>
    <radialGradient id="${u("tile")}" cx="40%" cy="30%" r="82%">
      <stop offset="0" stop-color="#143A44"/><stop offset="0.6" stop-color="#0D2A31"/><stop offset="1" stop-color="#071C21"/>
    </radialGradient>
    <linearGradient id="${u("bevel")}" x1="0" y1="0" x2="0" y2="1">
      <stop offset="0" stop-color="#FFFFFF" stop-opacity="0.22"/><stop offset="0.5" stop-color="#FFFFFF" stop-opacity="0"/><stop offset="1" stop-color="#000000" stop-opacity="0.5"/>
    </linearGradient>
    <radialGradient id="${u("moon")}" cx="35%" cy="30%" r="75%">
      <stop offset="0" stop-color="#F06A4E"/><stop offset="1" stop-color="#A92F1C"/>
    </radialGradient>
    ${scales("deep", "#1C3F5C", "#3E6E94", [14, 7])}
    ${scales("waves", "#2D5F86", "#C9A04A", [14, 9, 4])}
    <clipPath id="${u("clip")}"><rect width="120" height="120" rx="27"/></clipPath>
    <filter id="${u("grain")}" x="0" y="0" width="100%" height="100%">
      <feTurbulence type="fractalNoise" baseFrequency="0.95" numOctaves="3" seed="4" stitchTiles="stitch"/>
      <feColorMatrix type="matrix" values="0 0 0 0 0.75  0 0 0 0 0.8  0 0 0 0 0.75  0 0 0 0.09 0"/>
    </filter>
    <filter id="${u("lift")}" x="-20%" y="-30%" width="140%" height="180%">
      <feDropShadow dx="0" dy="1.6" stdDeviation="1.4" flood-color="#030C10" flood-opacity="0.55"/>
    </filter>
    <filter id="${u("paper")}" x="-15%" y="-15%" width="135%" height="140%" color-interpolation-filters="sRGB">
      <feGaussianBlur in="SourceAlpha" stdDeviation="${detailed ? 0.9 : 1.2}" result="height"/>
      ${
        detailed
          ? `<feSpecularLighting in="height" surfaceScale="2.4" specularConstant="0.55" specularExponent="18" lighting-color="#FFF8E6" result="shine">
        <feDistantLight azimuth="235" elevation="48"/>
      </feSpecularLighting>
      <feComposite in="shine" in2="SourceAlpha" operator="in" result="shine-in"/>
      <feTurbulence type="fractalNoise" baseFrequency="1.4" numOctaves="2" seed="11" result="noise"/>
      <feColorMatrix in="noise" type="matrix" values="0 0 0 0 0.35  0 0 0 0 0.3  0 0 0 0 0.2  0 0 0 0.2 0" result="tint"/>
      <feComposite in="tint" in2="SourceAlpha" operator="in" result="fibres"/>`
          : ""
      }
      <feGaussianBlur in="SourceAlpha" stdDeviation="2.6" result="blur"/>
      <feOffset in="blur" dx="2" dy="3.6" result="drop"/>
      <feFlood flood-color="#020A0D" flood-opacity="0.7"/>
      <feComposite in2="drop" operator="in" result="shadow"/>
      <feMerge>
        <feMergeNode in="shadow"/><feMergeNode in="SourceGraphic"/>
        ${detailed ? `<feMergeNode in="fibres"/><feMergeNode in="shine-in"/>` : ""}
      </feMerge>
    </filter>
  </defs>
  <g clip-path="url(#${u("clip")})">
    <rect width="120" height="120" fill="url(#${u("tile")})"/>
    ${detailed ? `<rect width="120" height="120" filter="url(#${u("grain")})"/>` : ""}
    <path d="M16 70 A50 50 0 0 1 112 52" fill="none" stroke="#C9A04A" stroke-width="${detailed ? 0.7 : 1.2}" opacity="0.85"/>
    ${detailed ? `<path d="M22 76 A44 44 0 0 1 106 58" fill="none" stroke="#EDE7D2" stroke-width="0.5" opacity="0.45"/>` : ""}
    <circle cx="101" cy="25" r="${detailed ? 4.6 : 6}" fill="url(#${u("moon")})" filter="url(#${u("lift")})"/>
    <path d="${back}" fill="${detailed ? `url(#${u("deep")})` : "#1C3F5C"}" filter="url(#${u("lift")})"/>
    <path d="${front}" fill="${detailed ? `url(#${u("waves")})` : "#2D5F86"}" filter="url(#${u("lift")})"/>
    <image x="${MARK.x}" y="${MARK.y}" width="${MARK.size}" height="${MARK.size}" href="${href}" filter="url(#${u("paper")})"/>
    <rect x="1" y="1" width="118" height="118" rx="26" fill="none" stroke="url(#${u("bevel")})" stroke-width="2"/>
  </g>`;
}
