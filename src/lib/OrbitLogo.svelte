<script lang="ts">
  import { LOGO_CENTER, logoRing, relief, stack } from "$lib/relief";

  let { size = 36 }: { size?: number } = $props();
  // Below about 48px the paper patterns, chips and fine rings turn to noise,
  // so the small logo keeps three plain raised bands and two bold rings.
  let detailed = $derived(size >= 48);
  const clipId = `orbit-${Math.random().toString(36).slice(2)}`;

  // The original Orbit layout: a sphere left of centre, rings around it and a
  // moon top right. The rings are now a raised ring of papers like the
  // picker's.
  const C = LOGO_CENTER;
  const { slats: fine, torn } = logoRing();
  const bold = relief({
    cx: C.x,
    cy: C.y,
    bands: stack(23, [
      { paint: "#D9412B", side: "#7E2214", width: 7 },
      { paint: "#C9A04A", side: "#7A5A1C", width: 8 },
      { paint: "#2D5F86", side: "#183A55", width: 12 },
    ]),
    from: 0,
    to: 360,
    step: 15,
    minHeight: 1,
    maxHeight: 3,
    seed: 3,
  });
  let slats = $derived(detailed ? fine : bold);
</script>

<svg width={size} height={size} viewBox="0 0 120 120" role="img" aria-label="Browzy">
  <defs>
    <radialGradient id="{clipId}-pond" gradientUnits="userSpaceOnUse" cx={C.x} cy={C.y} r="24">
      <stop offset="0" stop-color="#21405A" />
      <stop offset="1" stop-color="#091722" />
    </radialGradient>
  </defs>
  <clipPath id={clipId}><rect width="120" height="120" rx="28" /></clipPath>
  <g clip-path="url(#{clipId})">
    <rect width="120" height="120" fill="#142838" />
    <rect width="120" height="120" filter="url(#grain)" opacity="0.35" />
    <circle cx={C.x} cy={C.y} r="24" fill="url(#{clipId}-pond)" />
    <g filter="url(#lift-soft)">
      {#each slats as slat, i (i)}
        <path d={slat.d} fill={slat.side} transform="translate(0 {slat.height})" />
        <path d={slat.d} fill={slat.paint} />
      {/each}
    </g>
    {#if detailed}
      {#each torn as chip, i (i)}
        <rect
          x={chip.x - chip.w / 2}
          y={chip.y - chip.h / 2}
          width={chip.w}
          height={chip.h}
          rx={Math.min(chip.w, chip.h) / 2.5}
          fill={chip.paint}
          transform="rotate({chip.turn} {chip.x} {chip.y})"
        />
      {/each}
      <g fill="none" stroke="#C9A04A" stroke-width="1">
        <circle cx={C.x} cy={C.y} r="48" />
        <circle cx={C.x} cy={C.y} r="68" stroke-dasharray="2 4" />
      </g>
      <line x1={C.x} y1={C.y} x2="120" y2={C.y} stroke="#EDE7D2" stroke-width="0.8" stroke-dasharray="2 3" />
      <!-- A second guide out to the moon, stopping at its edge. -->
      <line x1={C.x} y1={C.y} x2="81.2" y2="34.3" stroke="#EDE7D2" stroke-width="0.8" stroke-dasharray="2 3" />
      <circle cx="82" cy={C.y} r="2.5" fill="#C9A04A" />
    {:else}
      <circle cx={C.x} cy={C.y} r="62" fill="none" stroke="#C9A04A" stroke-width="4" />
    {/if}
    <ellipse cx={C.x + 3} cy={C.y + (detailed ? 14 : 17)} rx={detailed ? 13 : 15} ry="3.5" fill="#050C12" opacity="0.45" />
    <g filter="url(#lift-soft)">
      <circle cx={C.x} cy={C.y} r={detailed ? 14 : 17} fill="url(#sphere)" />
      <circle cx="88" cy="30" r={detailed ? 8 : 11} fill="url(#moon)" />
    </g>
    <ellipse cx={C.x - 5} cy={C.y - 6} rx="4.5" ry="3" fill="#FFFFFF" opacity="0.55" />
  </g>
</svg>
