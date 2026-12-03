<script module lang="ts">
  import { invoke } from "@tauri-apps/api/core";

  // One request per browser for the life of the window.
  const cache = new Map<string, Promise<string | null>>();

  function iconUrl(id: string): Promise<string | null> {
    let pending = cache.get(id);
    if (!pending) {
      pending = invoke<ArrayBuffer>("browser_icon", { id })
        .then((bytes) => URL.createObjectURL(new Blob([bytes], { type: "image/png" })))
        .catch(() => null);
      cache.set(id, pending);
    }
    return pending;
  }
</script>

<script lang="ts">
  let { id, name, size = 40 }: { id: string; name: string; size?: number } = $props();

  let src = $state<string | null>(null);
  let initials = $derived(name.slice(0, 2));

  $effect(() => {
    let live = true;
    src = null;
    iconUrl(id).then((url) => {
      if (live) src = url;
    });
    return () => {
      live = false;
    };
  });
</script>

{#if src}
  <img {src} alt="" width={size} height={size} draggable="false" />
{:else}
  <span class="initials" style="width: {size}px; height: {size}px; font-size: {size * 0.38}px">{initials}</span>
{/if}

<style>
  img {
    display: block;
    object-fit: contain;
  }

  .initials {
    display: flex;
    align-items: center;
    justify-content: center;
    border-radius: 50%;
    background: radial-gradient(circle at 35% 32%, #fffcf2, #ece5cf 60%, #bdb294);
    color: #142838;
    font-family: "Fraunces Variable", Georgia, serif;
  }
</style>
