<!-- Shared SVG filters and paper patterns. Mount once per window; other
     SVGs refer to these ids with url(#…). -->
<svg width="0" height="0" style="position: absolute" aria-hidden="true">
  <defs>
    <filter id="grain" x="0" y="0" width="100%" height="100%">
      <feTurbulence type="fractalNoise" baseFrequency="0.85" numOctaves="3" seed="4" stitchTiles="stitch" />
      <feColorMatrix type="matrix" values="0 0 0 0 0.08  0 0 0 0 0.10  0 0 0 0 0.12  0 0 0 0.55 0" />
    </filter>
    <filter id="fibre" x="0" y="0" width="100%" height="100%">
      <feTurbulence type="fractalNoise" baseFrequency="0.02 0.6" numOctaves="2" seed="9" />
      <feColorMatrix type="matrix" values="0 0 0 0 0.3  0 0 0 0 0.25  0 0 0 0 0.15  0 0 0 0.35 0" />
    </filter>
    <filter id="lift" x="-20%" y="-20%" width="140%" height="160%">
      <feDropShadow dx="0" dy="4" stdDeviation="4" flood-color="#0A1620" flood-opacity="0.45" />
    </filter>
    <filter id="lift-soft" x="-20%" y="-20%" width="140%" height="160%">
      <feDropShadow dx="0" dy="2" stdDeviation="2" flood-color="#0A1620" flood-opacity="0.3" />
    </filter>
    <pattern id="waves" width="28" height="14" patternUnits="userSpaceOnUse">
      <rect width="28" height="14" fill="#2D5F86" />
      <g fill="none" stroke="#C9A04A" stroke-width="0.8" opacity="0.8">
        <path d="M0 14 A14 14 0 0 1 28 14" />
        <path d="M5 14 A9 9 0 0 1 23 14" />
        <path d="M10 14 A4 4 0 0 1 18 14" />
        <path d="M-14 7 A14 14 0 0 1 14 7" />
        <path d="M14 7 A14 14 0 0 1 42 7" />
      </g>
    </pattern>
    <pattern id="deep-waves" width="28" height="14" patternUnits="userSpaceOnUse">
      <rect width="28" height="14" fill="#1C3F5C" />
      <g fill="none" stroke="#3E6E94" stroke-width="0.8">
        <path d="M0 14 A14 14 0 0 1 28 14" />
        <path d="M7 14 A7 7 0 0 1 21 14" />
        <path d="M-14 7 A14 14 0 0 1 14 7" />
        <path d="M14 7 A14 14 0 0 1 42 7" />
      </g>
    </pattern>
    <pattern id="ticks" width="6" height="14" patternUnits="userSpaceOnUse">
      <rect width="6" height="14" fill="#C9A04A" />
      <rect width="1" height="14" fill="#8C6A24" />
    </pattern>
    <pattern id="leaves" width="22" height="22" patternUnits="userSpaceOnUse">
      <rect width="22" height="22" fill="#D9412B" />
      <path d="M4 18 C4 10 10 6 16 4 C14 10 10 16 4 18Z" fill="#B3301E" />
      <circle cx="17" cy="16" r="1.6" fill="#E8823A" />
    </pattern>
    <!-- Moss: a dark base with clumps and a lit fleck, for the forest ring. -->
    <pattern id="moss-deep" width="12" height="12" patternUnits="userSpaceOnUse">
      <rect width="12" height="12" fill="#1C3B24" />
      <circle cx="3" cy="4" r="2.2" fill="#2A5230" />
      <circle cx="9" cy="8.5" r="2.4" fill="#2A5230" />
      <circle cx="7.5" cy="2" r="1.4" fill="#12291A" />
      <circle cx="2.5" cy="3.2" r="0.9" fill="#4E7A44" />
      <circle cx="8.4" cy="7.6" r="0.9" fill="#4E7A44" />
    </pattern>
    <pattern id="moss" width="12" height="12" patternUnits="userSpaceOnUse">
      <rect width="12" height="12" fill="#2B5232" />
      <circle cx="4" cy="8" r="2.5" fill="#3F6B3D" />
      <circle cx="9.5" cy="3" r="2.1" fill="#3F6B3D" />
      <circle cx="1.5" cy="2" r="1.4" fill="#1E3F26" />
      <circle cx="3.2" cy="7" r="1" fill="#6E8F52" />
      <circle cx="9" cy="2.2" r="0.8" fill="#6E8F52" />
    </pattern>
    <pattern id="moss-light" width="12" height="12" patternUnits="userSpaceOnUse">
      <rect width="12" height="12" fill="#46703F" />
      <circle cx="3" cy="3" r="2.3" fill="#5E8A4D" />
      <circle cx="8.5" cy="9" r="2.4" fill="#5E8A4D" />
      <circle cx="9.5" cy="2.5" r="1.3" fill="#34593A" />
      <circle cx="2.4" cy="2.2" r="0.9" fill="#8AA765" />
      <circle cx="7.8" cy="8.2" r="0.9" fill="#8AA765" />
    </pattern>
    <radialGradient id="sphere" cx="35%" cy="32%" r="70%">
      <stop offset="0" stop-color="#FFFCF2" />
      <stop offset="0.6" stop-color="#ECE5CF" />
      <stop offset="1" stop-color="#BDB294" />
    </radialGradient>
    <radialGradient id="moon" cx="35%" cy="30%" r="75%">
      <stop offset="0" stop-color="#F06A4E" />
      <stop offset="1" stop-color="#A92F1C" />
    </radialGradient>
  </defs>
</svg>
