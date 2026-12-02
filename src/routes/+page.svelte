<script lang="ts">
  import { onMount } from "svelte";
  import { invoke } from "@tauri-apps/api/core";
  import { listen } from "@tauri-apps/api/event";

  type Profile = { id: string; name: string };
  type Browser = {
    id: string;
    name: string;
    engine: "chromium" | "gecko" | "dia" | "plain";
    supports_private: boolean;
    profiles: Profile[];
  };
  type Target = { browser: string; profile: string | null; private: boolean };
  type Rule = { domain: string; target: Target };
  type Row = { browser: Browser; profile: Profile | null };

  let url = $state<string | null>(null);
  let browsers = $state<Browser[]>([]);
  let rules = $state<Rule[]>([]);
  let remember = $state(false);
  let error = $state("");

  let rows = $derived<Row[]>(
    browsers.flatMap((browser): Row[] =>
      browser.profiles.length > 0
        ? browser.profiles.map((profile) => ({ browser, profile }))
        : [{ browser, profile: null }],
    ),
  );

  let host = $derived.by(() => {
    if (!url) return "";
    try {
      return new URL(url).host;
    } catch {
      return url;
    }
  });

  function label(row: Row): string {
    return row.profile ? `${row.browser.name} - ${row.profile.name}` : row.browser.name;
  }

  function targetLabel(target: Target): string {
    const browser = browsers.find((b) => b.id === target.browser);
    const profile = browser?.profiles.find((p) => p.id === target.profile);
    const name = browser?.name ?? target.browser;
    const base = profile ? `${name} - ${profile.name}` : name;
    return target.private ? `${base} (private)` : base;
  }

  async function refresh() {
    error = "";
    try {
      browsers = await invoke<Browser[]>("list_browsers");
      rules = await invoke<Rule[]>("list_rules");
    } catch (e) {
      error = String(e);
    }
  }

  async function showLink(next: string | null) {
    url = next;
    remember = false;
    await refresh();
  }

  async function choose(row: Row, isPrivate: boolean) {
    if (!url) return;
    if (isPrivate && !row.browser.supports_private) return;
    error = "";
    try {
      await invoke("open_link", {
        url,
        browser: row.browser.id,
        profile: row.profile?.id ?? null,
        private: isPrivate,
        remember,
      });
      url = null;
      await refresh();
    } catch (e) {
      error = String(e);
    }
  }

  async function dismiss() {
    url = null;
    await invoke("dismiss");
  }

  async function deleteRule(domain: string) {
    try {
      await invoke("delete_rule", { domain });
      await refresh();
    } catch (e) {
      error = String(e);
    }
  }

  function onKey(event: KeyboardEvent) {
    if (!url) return;
    if (event.key === "Escape") {
      event.preventDefault();
      dismiss();
      return;
    }
    // event.code keeps Shift+1 working on layouts where it types "!".
    const digit = /^Digit([1-9])$/.exec(event.code);
    if (digit) {
      const row = rows[Number(digit[1]) - 1];
      if (row) {
        event.preventDefault();
        choose(row, event.shiftKey);
      }
    } else if (event.key === "Enter" && rows[0]) {
      event.preventDefault();
      choose(rows[0], event.shiftKey);
    }
  }

  onMount(() => {
    // Listen before asking: a link that lands between the two calls is
    // either already pending or arrives as an event, never lost.
    const stop = listen<string>("pick", (event) => showLink(event.payload));
    stop
      .then(() => invoke<string | null>("get_pending"))
      .then(showLink)
      .catch((e) => (error = String(e)));
    return () => {
      stop.then((unlisten) => unlisten());
    };
  });
</script>

<svelte:window onkeydown={onKey} />

<main>
  {#if url}
    <header>
      <div class="host">{host}</div>
      <div class="url" title={url}>{url}</div>
    </header>

    {#if rows.length === 0}
      <p class="muted">No supported browsers found in /Applications.</p>
    {/if}

    <ul class="rows">
      {#each rows as row, i (row.browser.id + (row.profile?.id ?? ""))}
        <li>
          <button class="row" onclick={(e) => choose(row, e.shiftKey)}>
            <span class="key">{i < 9 ? i + 1 : ""}</span>
            <span class="name">{label(row)}</span>
          </button>
          {#if row.browser.supports_private}
            <button class="private" onclick={() => choose(row, true)} title="Open in a private window">
              Private
            </button>
          {/if}
        </li>
      {/each}
    </ul>

    <footer>
      <label><input type="checkbox" bind:checked={remember} /> Always use this for {host.replace(/^www\./, "")}</label>
      <span class="muted">1-9 pick · Shift = private · Esc cancel</span>
    </footer>
  {:else}
    <h1>Browzy</h1>
    <p class="muted">Set Browzy as your default browser, then click any link to choose where it opens.</p>

    <h2>Rules</h2>
    {#if rules.length === 0}
      <p class="muted">No rules yet. Tick "Always use this" in the picker to add one.</p>
    {:else}
      <ul class="list">
        {#each rules as rule (rule.domain)}
          <li>
            <span><strong>{rule.domain}</strong> → {targetLabel(rule.target)}</span>
            <button onclick={() => deleteRule(rule.domain)}>Remove</button>
          </li>
        {/each}
      </ul>
    {/if}

    <h2>Browsers found</h2>
    <ul class="list">
      {#each browsers as browser (browser.id)}
        <li>
          <span>
            <strong>{browser.name}</strong>
            {#if browser.profiles.length > 0}
              <span class="muted">{browser.profiles.map((p) => p.name).join(", ")}</span>
            {/if}
          </span>
          {#if browser.supports_private}<span class="muted">private</span>{/if}
        </li>
      {/each}
    </ul>
  {/if}

  {#if error}
    <p class="error">{error}</p>
  {/if}
</main>

<style>
  :global(:root) {
    --bg: #ffffff;
    --fg: #1c1c1e;
    --muted: #6e6e73;
    --line: #e5e5ea;
    --hover: #f2f2f7;
    --accent: #0a64d8;
    --error: #c62828;
  }

  @media (prefers-color-scheme: dark) {
    :global(:root) {
      --bg: #1c1c1e;
      --fg: #f2f2f7;
      --muted: #98989d;
      --line: #38383a;
      --hover: #2c2c2e;
      --accent: #4a9cff;
      --error: #ff6b6b;
    }
  }

  :global(body) {
    margin: 0;
    background: var(--bg);
    color: var(--fg);
    font: 13px/1.4 system-ui, sans-serif;
  }

  main {
    padding: 12px;
  }

  header {
    padding: 4px 4px 10px;
    border-bottom: 1px solid var(--line);
    margin-bottom: 6px;
  }

  .host {
    font-weight: 600;
    font-size: 15px;
  }

  .url {
    color: var(--muted);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  ul {
    list-style: none;
    margin: 0;
    padding: 0;
  }

  .rows li {
    display: flex;
    gap: 6px;
    align-items: center;
  }

  button {
    font: inherit;
    color: inherit;
    background: none;
    border: 1px solid var(--line);
    border-radius: 6px;
    padding: 4px 10px;
    cursor: pointer;
  }

  button:hover,
  button:focus-visible {
    background: var(--hover);
  }

  .row {
    flex: 1;
    display: flex;
    gap: 10px;
    align-items: center;
    text-align: left;
    border-color: transparent;
    padding: 8px;
  }

  .key {
    width: 18px;
    color: var(--muted);
    font-variant-numeric: tabular-nums;
  }

  .private {
    color: var(--muted);
  }

  footer {
    display: flex;
    flex-direction: column;
    gap: 6px;
    margin-top: 10px;
    padding-top: 10px;
    border-top: 1px solid var(--line);
  }

  h1 {
    font-size: 17px;
    margin: 4px 0;
  }

  h2 {
    font-size: 13px;
    margin: 18px 0 6px;
  }

  .list li {
    display: flex;
    justify-content: space-between;
    align-items: center;
    gap: 8px;
    padding: 6px 0;
    border-bottom: 1px solid var(--line);
  }

  .muted {
    color: var(--muted);
  }

  .error {
    color: var(--error);
  }
</style>
