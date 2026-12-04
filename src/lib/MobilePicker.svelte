<script lang="ts">
  import { onMount } from "svelte";
  import { invoke } from "@tauri-apps/api/core";
  import { listen } from "@tauri-apps/api/event";
  import BrowserIcon from "$lib/BrowserIcon.svelte";
  import type { Browser, Pick } from "$lib/types";

  // The phone version of the picker: a sheet over Home with one row per
  // browser. Phones have no profiles to choose, only a private mode.
  let url = $state<string | null>(null);
  let browsers = $state<Browser[]>([]);
  let remember = $state(false);
  let busy = $state(false);
  let error = $state("");

  let parsed = $derived.by(() => {
    try {
      return url ? new URL(url) : null;
    } catch {
      return null;
    }
  });
  let domain = $derived((parsed?.host ?? url ?? "").replace(/^www\./, ""));
  let path = $derived(parsed ? `${parsed.pathname}${parsed.search}`.replace(/^\/$/, "") : "");

  async function showLink(next: Pick | null) {
    url = next?.url ?? null;
    remember = false;
    error = "";
    if (!next) return;
    try {
      browsers = await invoke<Browser[]>("list_browsers");
    } catch (e) {
      error = String(e);
    }
  }

  async function open(browser: Browser, isPrivate: boolean) {
    if (!url || busy) return;
    busy = true;
    error = "";
    try {
      await invoke("open_link", { url, browser: browser.id, profile: null, private: isPrivate, remember });
      url = null;
    } catch (e) {
      error = String(e);
    } finally {
      busy = false;
    }
  }

  async function dismiss() {
    url = null;
    await invoke("dismiss");
  }

  onMount(() => {
    // Listen before asking, so a link that lands in between is not lost.
    const stopPick = listen<Pick>("pick", (event) => showLink(event.payload));
    stopPick
      .then(() => invoke<Pick | null>("get_pending"))
      .then(showLink)
      .catch((e) => (error = String(e)));
    return () => {
      stopPick.then((unlisten) => unlisten());
    };
  });
</script>

{#if url}
  <div class="scrim" role="presentation" onclick={dismiss}></div>
  <div class="sheet" role="dialog" aria-modal="true" aria-labelledby="sheet-domain">
    <div class="grip" aria-hidden="true"></div>
    <div class="link">
      <div class="eyebrow">Open link</div>
      <div id="sheet-domain" class="domain">{domain}</div>
      {#if path}<div class="path">{path}</div>{/if}
    </div>

    {#if browsers.length === 0 && !error}
      <p class="empty">No other browsers found. Install one to choose where links open.</p>
    {/if}
    <ul class="list">
      {#each browsers as browser (browser.id)}
        <li>
          <button type="button" class="row" disabled={busy} onclick={() => open(browser, false)}>
            <BrowserIcon id={browser.id} name={browser.name} size={36} />
            <span class="name">{browser.name}</span>
          </button>
          {#if browser.supports_private}
            <button type="button" class="private" disabled={busy} onclick={() => open(browser, true)}>Private</button>
          {/if}
        </li>
      {/each}
    </ul>

    <button type="button" class="switch" role="switch" aria-checked={remember} onclick={() => (remember = !remember)}>
      <span class="track" class:on={remember}><span class="thumb"></span></span>
      Always open {domain} here
    </button>

    {#if error}<p class="error" role="alert">{error}</p>{/if}
    <button type="button" class="cancel" onclick={dismiss}>Cancel</button>
  </div>
{/if}

<style>
  .scrim {
    position: fixed;
    inset: 0;
    z-index: 10;
    background: rgba(5, 12, 18, 0.5);
  }

  .sheet {
    position: fixed;
    left: 0;
    right: 0;
    bottom: 0;
    z-index: 11;
    display: flex;
    flex-direction: column;
    gap: 14px;
    max-height: 85vh;
    padding: 10px 20px calc(20px + env(safe-area-inset-bottom));
    overflow-y: auto;
    border-radius: 20px 20px 0 0;
    background: var(--paper);
    color: var(--ink);
    box-shadow: 0 -10px 30px rgba(5, 12, 18, 0.35);
  }

  .grip {
    align-self: center;
    width: 40px;
    height: 4px;
    border-radius: 2px;
    background: var(--line);
  }

  .eyebrow {
    font: 11px var(--mono);
    letter-spacing: 0.1em;
    text-transform: uppercase;
    color: var(--muted);
  }

  .domain {
    font: 400 26px/1.15 var(--serif);
    overflow-wrap: anywhere;
  }

  .path {
    font: 12px var(--mono);
    color: var(--muted);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .list {
    display: flex;
    flex-direction: column;
    gap: 8px;
    margin: 0;
    padding: 0;
    list-style: none;
  }

  .list li {
    display: flex;
    gap: 8px;
  }

  .row {
    flex: 1;
    display: flex;
    align-items: center;
    gap: 14px;
    min-height: 56px;
    padding: 8px 14px;
    border: 1px solid var(--line);
    border-radius: 14px;
    background: var(--ivory);
    color: inherit;
    font: 500 16px var(--sans);
    text-align: left;
  }

  .private {
    padding: 0 14px;
    border: 1px solid var(--line);
    border-radius: 14px;
    background: transparent;
    color: var(--ocean-text);
    font: 11px var(--mono);
    letter-spacing: 0.1em;
    text-transform: uppercase;
  }

  .switch {
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 4px 0;
    border: 0;
    background: none;
    color: var(--ink-soft);
    font: 14px var(--sans);
    text-align: left;
  }

  .track {
    position: relative;
    flex: none;
    width: 34px;
    height: 20px;
    border-radius: 10px;
    background: var(--line);
    transition: background 0.15s;
  }

  .track.on {
    background: var(--gold);
  }

  .thumb {
    position: absolute;
    top: 2px;
    left: 2px;
    width: 16px;
    height: 16px;
    border-radius: 50%;
    background: #fff;
    transition: transform 0.15s;
  }

  .track.on .thumb {
    transform: translateX(14px);
  }

  .cancel {
    min-height: 48px;
    border: 0;
    border-radius: 14px;
    background: var(--paper-deep);
    color: var(--ink);
    font: 500 15px var(--sans);
  }

  .empty,
  .error {
    margin: 0;
    font-size: 14px;
  }

  .error {
    color: var(--vermilion);
  }
</style>
