<script lang="ts">
  import { logoMarkup } from "$lib/logo";

  let { size = 36 }: { size?: number } = $props();
  const id = `logo-${Math.random().toString(36).slice(2)}`;
  // A fixed string from logo.ts with no outside input, so {@html} is safe.
  const markup = logoMarkup(id);
</script>

<svg width={size} height={size} viewBox="0 0 120 120" role="img" aria-label="Browzy">
  {@html markup}
</svg>
