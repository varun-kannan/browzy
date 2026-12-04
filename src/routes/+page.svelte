<script lang="ts">
  import { getCurrentWindow } from "@tauri-apps/api/window";
  import Picker from "$lib/Picker.svelte";
  import Home from "$lib/Home.svelte";
  import MobilePicker from "$lib/MobilePicker.svelte";
  import { IS_MOBILE } from "$lib/types";

  // Both desktop windows load this page; the window label picks the screen.
  // Phones have only the main window, so the picker is a sheet over Home.
  const label = getCurrentWindow().label;
</script>

{#if label === "picker"}
  <Picker />
{:else}
  <Home />
  {#if IS_MOBILE}<MobilePicker />{/if}
{/if}
