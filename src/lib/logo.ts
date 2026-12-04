// The Browzy mark in a 120 unit box: an ivory sphere inside one solid gold
// ring, with a red moon, on a navy plate. Shared by the in-app logo and the
// icon script, so both draw the same thing. The markup is a fixed string
// with no outside input; `id` only keeps gradient ids unique on a page.

export function logoMarkup(id: string): string {
  const u = (name: string) => `${id}-${name}`;
  const ring = `<ellipse cx="60" cy="64" rx="44" ry="14" fill="none"`;
  return `
  <defs>
    <radialGradient id="${u("plate")}" cx="32%" cy="22%" r="95%">
      <stop offset="0" stop-color="#2A4C66"/>
      <stop offset="0.55" stop-color="#142838"/>
      <stop offset="1" stop-color="#0A1621"/>
    </radialGradient>
    <radialGradient id="${u("sphere")}" cx="38%" cy="32%" r="72%">
      <stop offset="0" stop-color="#FFFBEF"/>
      <stop offset="0.5" stop-color="#EDE3C8"/>
      <stop offset="0.85" stop-color="#BFAE85"/>
      <stop offset="1" stop-color="#8C7B55"/>
    </radialGradient>
    <radialGradient id="${u("moon")}" cx="35%" cy="30%" r="75%">
      <stop offset="0" stop-color="#FF9A7E"/>
      <stop offset="0.5" stop-color="#D9412B"/>
      <stop offset="1" stop-color="#7E2214"/>
    </radialGradient>
    <linearGradient id="${u("gold")}" gradientUnits="userSpaceOnUse" x1="0" y1="48" x2="0" y2="80">
      <stop offset="0" stop-color="#F7DC93"/>
      <stop offset="0.45" stop-color="#C9A04A"/>
      <stop offset="1" stop-color="#6E4F16"/>
    </linearGradient>
    <clipPath id="${u("front")}"><rect x="0" y="64" width="120" height="60"/></clipPath>
    <clipPath id="${u("plate-clip")}"><rect width="120" height="120" rx="27"/></clipPath>
    <filter id="${u("lift")}" x="-30%" y="-30%" width="160%" height="170%">
      <feDropShadow dx="0" dy="2.2" stdDeviation="2" flood-color="#03080C" flood-opacity="0.55"/>
    </filter>
    <filter id="${u("soft")}" x="-50%" y="-50%" width="200%" height="200%">
      <feGaussianBlur stdDeviation="1.2"/>
    </filter>
  </defs>
  <g clip-path="url(#${u("plate-clip")})">
    <rect width="120" height="120" fill="url(#${u("plate")})"/>
    <rect x="0.75" y="0.75" width="118.5" height="118.5" rx="26.5" fill="none" stroke="#FFFFFF" stroke-opacity="0.08" stroke-width="1.5"/>
    <ellipse cx="62" cy="92" rx="30" ry="5" fill="#03080C" opacity="0.45" filter="url(#${u("soft")})"/>
    <g transform="rotate(-16 60 64)" filter="url(#${u("lift")})">
      ${ring} stroke="#4E3810" stroke-width="8"/>
      ${ring} stroke="url(#${u("gold")})" stroke-width="6.2" transform="translate(0 -0.6)"/>
    </g>
    <g filter="url(#${u("lift")})">
      <circle cx="60" cy="64" r="24" fill="url(#${u("sphere")})"/>
    </g>
    <ellipse cx="51.5" cy="54" rx="7.5" ry="4.5" fill="#FFFFFF" opacity="0.7" filter="url(#${u("soft")})"/>
    <g transform="rotate(-16 60 64)">
      <g clip-path="url(#${u("front")})" filter="url(#${u("lift")})">
        ${ring} stroke="#4E3810" stroke-width="8"/>
        ${ring} stroke="url(#${u("gold")})" stroke-width="6.2" transform="translate(0 -0.6)"/>
      </g>
      <g clip-path="url(#${u("front")})">
        <ellipse cx="60" cy="62.6" rx="44" ry="14" fill="none" stroke="#FFF0C2" stroke-opacity="0.55" stroke-width="1.1"/>
      </g>
    </g>
    <g filter="url(#${u("lift")})">
      <circle cx="94" cy="28" r="9.5" fill="url(#${u("moon")})"/>
    </g>
    <ellipse cx="91" cy="24.5" rx="3.2" ry="2" fill="#FFFFFF" opacity="0.6" filter="url(#${u("soft")})"/>
  </g>`;
}
