<script lang="ts">
  let { size = 36 }: { size?: number } = $props();
  // Below about 48px the dashed ring and guide lines turn to noise.
  let detailed = $derived(size >= 48);
  const clipId = `orbit-${Math.random().toString(36).slice(2)}`;
</script>

<svg width={size} height={size} viewBox="0 0 120 120" role="img" aria-label="Browzy">
  <clipPath id={clipId}><rect width="120" height="120" rx="28" /></clipPath>
  <g clip-path="url(#{clipId})">
    <rect width="120" height="120" fill="#183C2E" />
    <rect width="120" height="120" filter="url(#grain)" opacity="0.35" />
    {#if detailed}
      <g fill="none" stroke="#C9A04A" stroke-width="1.3">
        <circle cx="34" cy="64" r="30" />
        <circle cx="34" cy="64" r="48" />
        <circle cx="34" cy="64" r="66" stroke-dasharray="2 4" />
      </g>
      <line x1="34" y1="64" x2="120" y2="64" stroke="#C9A04A" stroke-width="0.8" stroke-dasharray="2 3" />
      <circle cx="82" cy="64" r="2.5" fill="#C9A04A" />
    {:else}
      <g fill="none" stroke="#C9A04A" stroke-width="5">
        <circle cx="34" cy="64" r="36" />
        <circle cx="34" cy="64" r="60" />
      </g>
    {/if}
    <g filter="url(#lift-soft)">
      <circle cx="34" cy="64" r={detailed ? 15 : 18} fill="url(#sphere)" />
      <circle cx="86" cy="32" r={detailed ? 8 : 11} fill="url(#moon)" />
    </g>
  </g>
</svg>
