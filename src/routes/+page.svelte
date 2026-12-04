<script lang="ts">
  import { getCurrentWindow } from "@tauri-apps/api/window";
  import Picker from "$lib/Picker.svelte";
  import Home from "$lib/Home.svelte";

  // Both windows load this page; the window label picks the screen.
  const label = getCurrentWindow().label;
</script>

{#if label === "picker"}
  <Picker />
{:else}
  <Home />
{/if}
