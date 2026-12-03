<script lang="ts">
  import "@fontsource-variable/fraunces";
  import "@fontsource-variable/inter";
  import "@fontsource/ibm-plex-mono/400.css";
  import "@fontsource/ibm-plex-mono/500.css";
  import Textures from "$lib/Textures.svelte";

  let { children } = $props();
</script>

<Textures />
{@render children()}

<style>
  :global(:root) {
    --paper: #e9e5d4;
    --paper-deep: #dcd8c4;
    --ivory: #f2eedf;
    --ink: #142838;
    --ink-soft: #3f3e2c;
    --muted: #5f5e48;
    --ocean: #2d5f86;
    --ocean-text: #1f4e73;
    --vermilion: #d9412b;
    --vermilion-edge: #9e2a18;
    --gold: #c9a04a;
    --gold-deep: #8c6a24;
    --sage: #8fa58c;
    --forest: #183c2e;
    --orange: #e8823a;
    --line: #c9bfa0;
    --serif: "Fraunces Variable", Georgia, serif;
    --sans: "Inter Variable", system-ui, sans-serif;
    --mono: "IBM Plex Mono", ui-monospace, monospace;
  }

  @media (prefers-color-scheme: dark) {
    :global(:root) {
      --paper: #142838;
      --paper-deep: #10202d;
      --ivory: #1d3447;
      --ink: #f2eedf;
      --ink-soft: #c9d3db;
      --muted: #a9b6c2;
      --ocean-text: #8db6d6;
      --line: #3a5266;
    }
  }

  :global(html),
  :global(body) {
    margin: 0;
    height: 100%;
    /* The picker window is transparent; only its card is painted. */
    background: transparent;
    font-family: var(--sans);
    -webkit-font-smoothing: antialiased;
    user-select: none;
    -webkit-user-select: none;
  }

  :global(button) {
    font: inherit;
    cursor: pointer;
  }
</style>
