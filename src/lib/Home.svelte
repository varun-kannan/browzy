<script lang="ts">
  import { onMount } from "svelte";
  import { invoke } from "@tauri-apps/api/core";
  import { listen } from "@tauri-apps/api/event";
  import { getCurrentWindow } from "@tauri-apps/api/window";
  import BrowserIcon from "$lib/BrowserIcon.svelte";
  import OrbitLogo from "$lib/OrbitLogo.svelte";
  import { PAPERS, chips, polar, relief } from "$lib/relief";
  import { IS_ANDROID, IS_IOS, IS_MAC, IS_MOBILE, MOD_LABEL, type Browser, type Rule, type Target } from "$lib/types";

  let browsers = $state<Browser[]>([]);
  let rules = $state<Rule[]>([]);
  let error = $state("");
  let isDefault = $state<boolean | null>(null);
  let atLogin = $state(false);

  const IS_WINDOWS = typeof navigator !== "undefined" && /Windows/.test(navigator.userAgent);
  const DEFAULT_HINT = IS_MAC
    ? "Opens Desktop & Dock settings. Pick Browzy under Default web browser."
    : IS_WINDOWS
      ? "Opens Default apps. Pick Browzy for HTTP and HTTPS."
      : IS_ANDROID
        ? "Android asks whether Browzy should be your browser app."
        : IS_IOS
          ? "Opens Browzy's settings. Pick Browzy under Default Browser App."
          : "Makes Browzy the handler for web links.";

  // iOS only: Browzy is a browser there, so it can open typed addresses.
  let address = $state("");

  async function browse(event: SubmitEvent) {
    event.preventDefault();
    if (!address.trim()) return;
    try {
      await invoke("browse", { url: address.trim() });
      address = "";
    } catch (e) {
      error = String(e);
    }
  }

  // The picker numbers only the browsers it shows.
  let visible = $derived(browsers.filter((b) => !b.hidden));

  /** A rule being added (previous is null) or edited. */
  type Draft = { previous: string | null; domain: string } & Target;
  let draft = $state<Draft | null>(null);
  let draftError = $state("");
  let draftBrowser = $derived(browsers.find((b) => b.id === draft?.browser));

  // The header's globe: a relief ring of our papers rising over a patterned sea.
  // Geometry is drawn around (0, 0) and moved into place, so the ring keeps
  // its size and hugs the right edge as the window resizes.
  const HORIZON = 172;
  const BAND_WIDTH = 12;
  const BANDS = PAPERS.map((paper, i) => ({ ...paper, radius: 84 + i * BAND_WIDTH, width: BAND_WIDTH }));
  const OUTER_EDGE = BANDS[BANDS.length - 1].radius + BAND_WIDTH / 2;
  const POND = 78;
  const slats = relief({ cx: 0, cy: 0, bands: BANDS, from: 180, to: 360, step: 4, minHeight: 2, maxHeight: 5, seed: 7 });
  const torn = chips({
    cx: 0,
    cy: 0,
    edge: OUTER_EDGE,
    from: 176,
    to: 364,
    count: 260,
    spread: 40,
    size: 5,
    near: ["url(#waves)", "url(#waves)", "#8FA58C"],
    far: ["url(#waves)", "#8FA58C", "url(#ticks)", "#E8823A"],
    seed: 13,
  });
  const ORBITS: [number, number, number, string][] = [
    [152, 196, 320, "#EDE7D2"],
    [166, 214, 344, "#C9A04A"],
  ];
  const MOON = polar(0, 0, 166, 318);
  // The rolling wave hills from the first design, drawn on an 884 x 230 grid
  // and stretched across the header's width (patterns keep their size).
  function hill(points: string): string {
    const k = headerWidth / 884;
    return points.replace(/(-?\d+(?:\.\d+)?) (-?\d+(?:\.\d+)?)/g, (_, x, y) => `${Number(x) * k} ${Number(y) + 30}`);
  }

  function arc(radius: number, from: number, to: number): string {
    const a = polar(0, 0, radius, from);
    const b = polar(0, 0, radius, to);
    return `M${a.x} ${a.y} A${radius} ${radius} 0 ${to - from > 180 ? 1 : 0} 1 ${b.x} ${b.y}`;
  }

  let headerWidth = $state(884);
  // On narrow windows the ring slides off the right edge rather than
  // running into the title.
  let globeX = $derived(Math.max(headerWidth - 200, 560));

  function targetLabel(target: Target): string {
    const browser = browsers.find((b) => b.id === target.browser);
    const profile = browser?.profiles.find((p) => p.id === target.profile);
    const name = browser?.name ?? target.browser;
    const base = profile ? `${name} · ${profile.name}` : name;
    return target.private ? `${base} · private` : base;
  }

  function browserOf(target: Target): Browser | undefined {
    return browsers.find((b) => b.id === target.browser);
  }

  function profileName(target: Target): string | null {
    return browserOf(target)?.profiles.find((p) => p.id === target.profile)?.name ?? null;
  }

  // Profile names for a tile, two at most, then a count of the rest.
  function profileList(browser: Browser): string[] {
    const names = browser.profiles.map((p) => p.name);
    return names.length > 2 ? [...names.slice(0, 2), `+${names.length - 2}`] : names;
  }

  function profileCount(browser: Browser): string {
    const n = browser.profiles.length;
    if (browser.engine === "plain") return "no profiles";
    return n === 1 ? "1 profile" : `${n} profiles`;
  }

  async function refresh() {
    error = "";
    try {
      [browsers, rules, isDefault, atLogin] = await Promise.all([
        invoke<Browser[]>("list_browsers", { all: true }),
        invoke<Rule[]>("list_rules"),
        invoke<boolean | null>("default_status"),
        invoke<boolean>("get_login_item"),
      ]);
    } catch (e) {
      error = String(e);
    }
  }

  async function setDefault() {
    try {
      await invoke("make_default");
      isDefault = await invoke<boolean | null>("default_status");
    } catch (e) {
      error = String(e);
    }
  }

  async function toggleLogin() {
    try {
      await invoke("set_login_item", { enabled: !atLogin });
      atLogin = !atLogin;
    } catch (e) {
      error = String(e);
    }
  }

  function startAdd() {
    const first = visible[0] ?? browsers[0];
    draft = { previous: null, domain: "", browser: first?.id ?? "", profile: null, private: false };
    draftError = "";
  }

  function startEdit(rule: Rule) {
    draft = { previous: rule.domain, domain: rule.domain, ...rule.target };
    draftError = "";
  }

  // A new browser may lack the chosen profile or a private mode.
  function fitDraft() {
    const d = draft;
    if (!d) return;
    const browser = browsers.find((b) => b.id === d.browser);
    if (!browser?.profiles.some((p) => p.id === d.profile)) d.profile = null;
    if (!browser?.supports_private) d.private = false;
  }

  async function saveDraft() {
    if (!draft) return;
    const { previous, domain, browser, profile } = draft;
    try {
      await invoke("save_rule", { domain, previous, target: { browser, profile, private: draft.private } });
      draft = null;
      await refresh();
    } catch (e) {
      draftError = String(e);
    }
  }

  async function saveLayout(next: Browser[]) {
    browsers = next;
    try {
      await invoke("set_browser_layout", {
        order: next.map((b) => b.id),
        hidden: next.filter((b) => b.hidden).map((b) => b.id),
      });
    } catch (e) {
      error = String(e);
    }
  }

  function moveBrowser(index: number, step: number) {
    const to = index + step;
    if (to < 0 || to >= browsers.length) return;
    const next = [...browsers];
    [next[index], next[to]] = [next[to], next[index]];
    saveLayout(next);
  }

  function toggleHidden(index: number) {
    saveLayout(browsers.map((b, i) => (i === index ? { ...b, hidden: !b.hidden } : b)));
  }

  async function deleteRule(domain: string) {
    try {
      await invoke("delete_rule", { domain });
      await refresh();
    } catch (e) {
      error = String(e);
    }
  }

  onMount(() => {
    refresh();
    const stopRules = listen("rules-changed", refresh);
    const stopLogin = listen<boolean>("login-changed", ({ payload }) => (atLogin = payload));
    const stopFocus = getCurrentWindow().onFocusChanged(({ payload: focused }) => {
      if (focused) refresh();
    });
    return () => {
      stopRules.then((unlisten) => unlisten());
      stopLogin.then((unlisten) => unlisten());
      stopFocus.then((unlisten) => unlisten());
    };
  });
</script>

{#snippet editor(d: Draft)}
  <form
    class="editor paper"
    onsubmit={(event) => {
      event.preventDefault();
      saveDraft();
    }}
  >
    <span class="strip" class:private={d.private}></span>
    <label class="field wide">
      <span>Site</span>
      <!-- svelte-ignore a11y_autofocus -->
      <input bind:value={d.domain} placeholder="github.com" autocapitalize="off" autocomplete="off" spellcheck="false" autofocus required />
    </label>
    <label class="field">
      <span>Browser</span>
      <select bind:value={d.browser} onchange={fitDraft}>
        {#each browsers as b (b.id)}
          <option value={b.id}>{b.name}</option>
        {/each}
      </select>
    </label>
    {#if draftBrowser && draftBrowser.profiles.length > 0}
      <label class="field">
        <span>Profile</span>
        <select bind:value={d.profile}>
          <option value={null}>Last used</option>
          {#each draftBrowser.profiles as p (p.id)}
            <option value={p.id}>{p.name}</option>
          {/each}
        </select>
      </label>
    {/if}
    <div class="editor-foot">
      {#if draftBrowser?.supports_private}
        <label class="check"><input type="checkbox" bind:checked={d.private} /> Private window</label>
      {/if}
      <span class="grow"></span>
      <button type="button" class="ghost" onclick={() => (draft = null)}>Cancel</button>
      <button type="submit" class="primary">Save rule</button>
    </div>
    {#if draftError}<p class="error-inline" role="alert">{draftError}</p>{/if}
  </form>
{/snippet}

<div class="window">
  <svg class="layer" width="100%" height="100%" aria-hidden="true">
    <rect class="fibre" width="100%" height="100%" filter="url(#fibre)" />
  </svg>

  <nav aria-label="Browzy">
    <svg class="layer" width="100%" height="100%" preserveAspectRatio="none" aria-hidden="true">
      <rect width="100%" height="100%" filter="url(#grain)" opacity="0.45" />
    </svg>
    <div class="drag" data-tauri-drag-region></div>
    <div class="brand">
      <OrbitLogo size={36} />
      <span>Browzy</span>
    </div>
    <div class="setup">
      <p class="status">
        <span class="dot" class:on={isDefault}></span>
        {#if isDefault}
          Browzy is your default browser. Every link you click comes here first.
        {:else if isDefault === false}
          Browzy is not your default browser yet, so links skip it.
        {:else}
          Make Browzy your default browser so every link comes here first.
        {/if}
      </p>
      {#if !isDefault}
        <button type="button" class="primary" onclick={setDefault}>Set as default</button>
        <p class="hint">{DEFAULT_HINT}</p>
      {/if}
      {#if IS_IOS}
        <form class="address" onsubmit={browse}>
          <input type="text" inputmode="url" autocapitalize="off" autocorrect="off" spellcheck="false" placeholder="Enter a web address" aria-label="Address" bind:value={address} />
          <button type="submit" class="primary">Go</button>
        </form>
      {/if}
      {#if !IS_MOBILE}
        <button type="button" class="switch" role="switch" aria-checked={atLogin} onclick={toggleLogin}>
          <span class="track" class:on={atLogin}><span class="thumb"></span></span>
          Start at login
        </button>
      {/if}
    </div>
    <div class="side-waves">
      <svg width="100%" height="120" aria-hidden="true">
        <path d="M-10 40 C40 0 90 40 140 10 S220 -10 260 4 S340 20 400 0 V130 H-10Z" fill="url(#deep-waves)" />
        <path d="M-10 80 C50 50 100 90 160 60 S230 50 270 62 S350 70 400 56 V130 H-10Z" fill="url(#waves)" filter="url(#lift)" />
      </svg>
    </div>
  </nav>

  <main>
    <header data-tauri-drag-region bind:clientWidth={headerWidth}>
      <svg class="layer" aria-hidden="true">
        <defs>
          <radialGradient id="home-pond" cx="50%" cy="100%" r="100%">
            <stop offset="0" stop-color="#21405A" />
            <stop offset="0.65" stop-color="#132A3B" />
            <stop offset="1" stop-color="#091722" />
          </radialGradient>
          <filter id="home-slat" x="-5%" y="-5%" width="110%" height="115%">
            <feDropShadow dx="0" dy="3" stdDeviation="2.5" flood-color="#050C12" flood-opacity="0.55" />
          </filter>
          <filter id="home-chip" x="-40%" y="-40%" width="180%" height="200%">
            <feDropShadow dx="0" dy="1.5" stdDeviation="1.2" flood-color="#050C12" flood-opacity="0.6" />
          </filter>
        </defs>
        <rect width="100%" height="100%" fill="#DCD8C4" />
        <rect width="100%" height="100%" filter="url(#grain)" opacity="0.45" />

        <g transform="translate({globeX} {HORIZON})">
          {#each ORBITS as [radius, from, to, colour] (radius)}
            <path d={arc(radius, from, to)} fill="none" stroke={colour} stroke-width="1" opacity="0.8" />
          {/each}
          <g filter="url(#home-slat)">
            {#each slats as slat, i (i)}
              <path d={slat.d} fill={slat.side} transform="translate(0 {slat.height})" />
              <path d={slat.d} fill={slat.side} transform="translate(0 {slat.height / 2})" />
              <path d={slat.d} fill={slat.paint} />
            {/each}
          </g>
          <g filter="url(#home-chip)">
            {#each torn as chip, i (i)}
              <rect
                x={chip.x - chip.w / 2}
                y={chip.y - chip.h / 2}
                width={chip.w}
                height={chip.h}
                rx="1"
                fill={chip.paint}
                transform="rotate({chip.turn} {chip.x} {chip.y})"
              />
            {/each}
          </g>
          <path d="M{-POND} 0 A{POND} {POND} 0 0 1 {POND} 0Z" fill="url(#home-pond)" />
          <path d="M{-POND} 0 A{POND} {POND} 0 0 1 {POND} 0" fill="none" stroke="#C9A04A" stroke-width="1" />
          <path d="M-58 0 A58 58 0 0 1 58 0" fill="none" stroke="#EDE7D2" stroke-width="0.8" stroke-dasharray="1 5" opacity="0.6" />
          <circle cx={MOON.x} cy={MOON.y} r="9" fill="url(#moon)" filter="url(#lift-soft)" />
        </g>

        <!-- Wave hills hide the foot of the ring; the sphere rests on the crest. -->
        <path d={hill("M0 170 C120 120 220 150 330 140 C450 128 520 90 640 120 C730 142 810 120 884 104 L884 230 L0 230Z")} fill="url(#deep-waves)" filter="url(#lift)" />
        <path d={hill("M0 190 C140 160 260 186 380 172 C500 158 600 140 720 162 C800 176 850 166 884 158 L884 230 L0 230Z")} fill="url(#waves)" filter="url(#lift)" />
        <path d={hill("M520 230 C560 196 610 176 680 186 C740 194 790 214 820 230Z")} fill="url(#leaves)" filter="url(#lift)" />
        <path d={hill("M0 214 C160 196 300 214 460 206 C600 200 760 212 884 204 L884 230 L0 230Z")} fill="#8FA58C" filter="url(#lift)" />

        <g transform="translate({globeX} {HORIZON - 14})">
          <ellipse cx="4" cy="20" rx="20" ry="5" fill="#050C12" opacity="0.45" />
          <circle r="22" fill="url(#sphere)" filter="url(#lift)" />
          <ellipse cx="-7" cy="-9" rx="7" ry="4.5" fill="#FFFFFF" opacity="0.5" />
        </g>
      </svg>
      <div class="intro">
        <div class="eyebrow">Rules · {rules.length}</div>
        <h1>Where links go</h1>
        <p>Sites with a rule open straight away. Everything else shows the picker.</p>
      </div>
    </header>

    <div class="columns">
      <section aria-labelledby="rules-heading">
        <div class="heading">
          <h2 id="rules-heading">Rules</h2>
          <span class="hair"></span>
          <span class="count">{rules.length} {rules.length === 1 ? "site" : "sites"}</span>
          <button type="button" class="add" onclick={startAdd} disabled={draft?.previous === null}>+ Add rule</button>
        </div>
        {#if draft && draft.previous === null}
          {@render editor(draft)}
        {/if}
        {#if rules.length === 0 && !draft}
          <div class="empty paper">
            <div>
              <p class="empty-title">No rules yet</p>
              <ol class="steps">
                {#if IS_MOBILE}
                  <li>Tap any link and the picker opens.</li>
                  <li>Choose a browser.</li>
                  <li>Turn on <strong>Always open here</strong> and that site skips the picker next time.</li>
                {:else}
                  <li>Click any link and the picker opens.</li>
                  <li>Choose a browser and profile.</li>
                  <li>Turn on <strong>Always open here</strong> ({MOD_LABEL}R) and that site skips the picker next time.</li>
                {/if}
              </ol>
            </div>
          </div>
        {:else}
          <ul class="rules">
            {#each rules as rule (rule.domain)}
              {@const browser = browserOf(rule.target)}
              {@const profile = profileName(rule.target)}
              {#if draft && draft.previous === rule.domain}
                <li>{@render editor(draft)}</li>
              {:else}
              <li class="rule-card paper">
                <span class="strip" class:private={rule.target.private}></span>
                <span class="monogram" aria-hidden="true">{rule.domain.slice(0, 1)}</span>
                <div class="rule-text">
                  <div class="domain">{rule.domain} <span class="sub">and subdomains</span></div>
                  <div class="target" aria-label="Opens in {targetLabel(rule.target)}">
                    <svg class="arrow" width="18" height="10" viewBox="0 0 18 10" aria-hidden="true">
                      <path d="M0 5h15M11 1l4 4-4 4" fill="none" stroke="#C9A04A" stroke-width="1.3" />
                    </svg>
                    {#if browser}
                      <BrowserIcon id={browser.id} name={browser.name} size={20} />
                    {/if}
                    <span class="target-name">{browser?.name ?? rule.target.browser}</span>
                    {#if profile}<span class="target-meta">{profile}</span>{/if}
                    {#if rule.target.private}<span class="badge">private</span>{/if}
                  </div>
                </div>
                <button type="button" class="remove edit" aria-label="Edit rule for {rule.domain}" onclick={() => startEdit(rule)}>
                  <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" aria-hidden="true"><path d="M4 20h4L19 9l-4-4L4 16zM13 7l4 4" /></svg>
                </button>
                <button type="button" class="remove" aria-label="Remove rule for {rule.domain}" onclick={() => deleteRule(rule.domain)}>
                  <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" aria-hidden="true"><path d="M6 6l12 12M18 6L6 18" /></svg>
                </button>
              </li>
              {/if}
            {/each}
          </ul>
        {/if}
      </section>

      <section aria-labelledby="browsers-heading">
        <div class="heading">
          <h2 id="browsers-heading">Browsers</h2>
          <span class="hair"></span>
          <span class="count">{browsers.length} found</span>
        </div>
        <ul class="tiles">
          {#each browsers as browser, i (browser.id)}
            {@const key = visible.findIndex((b) => b.id === browser.id)}
            <li class="tile paper" class:dim={browser.hidden}>
              {#if !IS_MOBILE && key >= 0 && key < 9}<span class="key" title="Press {key + 1} in the picker">{key + 1}</span>{/if}
              <span class="icon"><BrowserIcon id={browser.id} name={browser.name} size={52} /></span>
              <div class="tile-name">{browser.name}</div>
              <div class="sub">{profileCount(browser)}</div>
              {#if browser.profiles.length > 0 || browser.supports_private}
                <div class="tags">
                  {#each profileList(browser) as name (name)}
                    <span class="tag">{name}</span>
                  {/each}
                  {#if browser.supports_private}<span class="badge">private</span>{/if}
                </div>
              {/if}
              <div class="tile-tools">
                <button type="button" aria-label="Move {browser.name} earlier" disabled={i === 0} onclick={() => moveBrowser(i, -1)}>
                  <svg width="12" height="12" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" aria-hidden="true"><path d="M15 5l-7 7 7 7" /></svg>
                </button>
                <button
                  type="button"
                  class="eye"
                  aria-pressed={!browser.hidden}
                  aria-label="{browser.hidden ? 'Show' : 'Hide'} {browser.name} in the picker"
                  onclick={() => toggleHidden(i)}
                >
                  {browser.hidden ? "Hidden" : "Shown"}
                </button>
                <button type="button" aria-label="Move {browser.name} later" disabled={i === browsers.length - 1} onclick={() => moveBrowser(i, 1)}>
                  <svg width="12" height="12" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" aria-hidden="true"><path d="M9 5l7 7-7 7" /></svg>
                </button>
              </div>
            </li>
          {/each}
        </ul>
      </section>
    </div>

    {#if error}
      <p class="error" role="alert">{error}</p>
    {/if}
  </main>
</div>

<style>
  .window {
    position: relative;
    display: flex;
    height: 100vh;
    overflow: hidden;
    background: var(--paper);
    color: var(--ink);
  }

  .fibre {
    opacity: 0.55;
  }

  @media (prefers-color-scheme: dark) {
    .fibre {
      opacity: 0.15;
    }
  }

  .layer {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    pointer-events: none;
  }

  nav {
    position: relative;
    flex: none;
    width: 236px;
    display: flex;
    flex-direction: column;
    gap: 20px;
    padding: 0 18px;
    overflow: hidden;
    background: #142838;
    color: #f2eedf;
  }

  .drag {
    height: 40px;
    flex: none;
  }

  .brand {
    position: relative;
    display: flex;
    align-items: center;
    gap: 10px;
    font: 24px var(--serif);
  }

  .setup {
    position: relative;
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: 12px;
    padding-top: 14px;
    border-top: 1px solid #6e5a2c;
  }

  .status,
  .hint {
    margin: 0;
    font: 12px/1.6 var(--mono);
    color: #a9b6c2;
  }

  .hint {
    margin-top: -4px;
    font-size: 11px;
    color: #7f8f9c;
  }

  .dot {
    display: inline-block;
    width: 8px;
    height: 8px;
    margin-right: 4px;
    border-radius: 50%;
    background: #d9412b;
    vertical-align: 1px;
  }

  .dot.on {
    background: #8fa58c;
  }

  button {
    font: inherit;
    cursor: pointer;
  }

  button:disabled {
    cursor: default;
    opacity: 0.4;
  }

  .primary {
    padding: 7px 14px;
    border: 0;
    border-radius: 10px;
    background: #c9a04a;
    color: #2a1e06;
    font-size: 13px;
    font-weight: 500;
    box-shadow: inset 0 1px 0 rgba(255, 255, 255, 0.35), 0 3px 8px -3px rgba(5, 12, 18, 0.6);
  }

  .primary:hover {
    background: #d6af5c;
  }

  .ghost {
    padding: 7px 12px;
    border: 1px solid var(--line);
    border-radius: 10px;
    background: transparent;
    color: var(--ink-soft);
    font-size: 13px;
  }

  .switch {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 0;
    border: 0;
    background: none;
    color: #f2eedf;
    font-size: 13px;
  }

  .track {
    position: relative;
    flex: none;
    width: 32px;
    height: 18px;
    border-radius: 9px;
    background: #4a5a66;
    transition: background 0.15s;
  }

  .track.on {
    background: #8fa58c;
  }

  .thumb {
    position: absolute;
    top: 3px;
    left: 3px;
    width: 12px;
    height: 12px;
    border-radius: 6px;
    background: #f2eedf;
    transition: left 0.15s;
  }

  .track.on .thumb {
    left: 17px;
    background: #c9a04a;
  }

  button:focus-visible,
  input:focus-visible,
  select:focus-visible {
    outline: 2px solid #2d5f86;
    outline-offset: 2px;
  }

  .add {
    padding: 4px 10px;
    border: 1px solid var(--gold);
    border-radius: 999px;
    background: transparent;
    color: var(--gold-deep);
    font: 11px var(--mono);
    letter-spacing: 0.06em;
    text-transform: uppercase;
  }

  .editor {
    display: grid;
    grid-template-columns: minmax(0, 1fr) minmax(0, 1fr);
    gap: 10px 12px;
    padding: 16px 16px 14px 24px;
  }

  .field {
    display: flex;
    flex-direction: column;
    gap: 4px;
    min-width: 0;
  }

  .field.wide,
  .editor-foot,
  .error-inline {
    grid-column: 1 / -1;
  }

  .field span {
    font: 10px var(--mono);
    letter-spacing: 0.1em;
    text-transform: uppercase;
    color: var(--muted);
  }

  /* Flat fields pressed into the card, instead of the system's glossy
     menus. */
  .field input,
  .field select {
    appearance: none;
    -webkit-appearance: none;
    min-width: 0;
    height: 36px;
    padding: 0 12px;
    border: 1px solid var(--line);
    border-radius: 10px;
    background-color: var(--paper-deep);
    box-shadow: inset 0 1px 3px rgba(5, 12, 18, 0.18);
    color: var(--ink);
    font: 14px var(--sans);
  }

  .field select {
    padding-right: 32px;
    background-image: url("data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' width='12' height='8' viewBox='0 0 12 8'%3E%3Cpath d='M1 1.5l5 5 5-5' fill='none' stroke='%23C9A04A' stroke-width='1.6'/%3E%3C/svg%3E");
    background-repeat: no-repeat;
    background-position: right 12px center;
    cursor: pointer;
  }

  .field input::placeholder {
    color: var(--muted);
  }

  .field input:focus,
  .field select:focus {
    border-color: var(--gold);
    outline: none;
  }

  .check input {
    accent-color: #c9a04a;
  }

  .editor-foot {
    display: flex;
    align-items: center;
    gap: 8px;
  }

  .grow {
    flex: 1;
  }

  .check {
    display: flex;
    align-items: center;
    gap: 6px;
    font-size: 13px;
  }

  .error-inline {
    margin: 0;
    font-size: 12px;
    color: var(--vermilion);
  }

  .side-waves {
    position: absolute;
    left: 0;
    right: 0;
    bottom: 0;
    line-height: 0;
  }

  main {
    position: relative;
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
    overflow-y: auto;
  }

  header {
    position: relative;
    flex: none;
    height: 260px;
    overflow: hidden;
  }

  .intro {
    position: relative;
    padding: 34px 36px 0;
    display: flex;
    flex-direction: column;
    gap: 6px;
    max-width: 380px;
    color: #142838;
    pointer-events: none;
  }

  .eyebrow,
  .count,
  .sub {
    font: 11px var(--mono);
    letter-spacing: 0.1em;
    text-transform: uppercase;
  }

  .eyebrow {
    color: #4d4c38;
  }

  h1 {
    margin: 0;
    font: 400 44px/1.05 var(--serif);
  }

  .intro p {
    margin: 0;
    max-width: 340px;
    font-size: 14px;
    color: #3f3e2c;
  }

  .columns {
    display: grid;
    grid-template-columns: minmax(0, 1.25fr) minmax(0, 1fr);
    gap: 28px;
    padding: 26px 36px 36px;
  }

  section {
    display: flex;
    flex-direction: column;
    gap: 12px;
  }

  .heading {
    display: flex;
    align-items: center;
    gap: 12px;
  }

  h2 {
    margin: 0;
    font: 400 22px var(--serif);
  }

  .hair {
    flex: 1;
    height: 1px;
    background: var(--gold);
  }

  .count,
  .sub {
    color: var(--muted);
  }

  ul {
    margin: 0;
    padding: 0;
    list-style: none;
  }

  /* Cards are ivory paper with a fibre texture and a soft lift. */
  .paper {
    position: relative;
    overflow: hidden;
    border-radius: 16px;
    background: var(--ivory);
    box-shadow:
      inset 0 1px 0 rgba(255, 253, 245, 0.55),
      0 1px 2px rgba(20, 40, 56, 0.12),
      0 8px 18px -8px rgba(20, 40, 56, 0.35);
  }

  .paper::before {
    content: "";
    position: absolute;
    inset: 0;
    background: repeating-linear-gradient(90deg, rgba(120, 100, 60, 0.035) 0 1px, transparent 1px 3px);
    pointer-events: none;
  }

  .rules {
    display: flex;
    flex-direction: column;
    gap: 10px;
  }

  .rule-card {
    display: flex;
    align-items: center;
    gap: 14px;
    padding: 14px 14px 14px 22px;
  }

  /* A strip down the left edge: vermilion for a normal window, ocean for a
     private one. */
  .strip {
    position: absolute;
    left: 0;
    top: 0;
    bottom: 0;
    width: 8px;
    background: #d9412b;
    box-shadow: inset -1px 0 0 rgba(0, 0, 0, 0.2);
  }

  .strip.private {
    background: #2d5f86;
  }

  .monogram {
    width: 40px;
    height: 40px;
    flex: none;
    display: flex;
    align-items: center;
    justify-content: center;
    border-radius: 50%;
    background: radial-gradient(circle at 35% 30%, #3e6e94, #1f4566 70%, #142838);
    box-shadow: inset 0 1px 2px rgba(255, 255, 255, 0.25), 0 3px 6px -2px rgba(5, 12, 18, 0.6);
    color: #f2eedf;
    font: 18px var(--serif);
    text-transform: lowercase;
  }

  .rule-text {
    flex: 1;
    min-width: 0;
  }

  .domain {
    font: 18px var(--serif);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .domain .sub {
    margin-left: 6px;
  }

  .target {
    display: flex;
    align-items: center;
    gap: 7px;
    margin-top: 5px;
    min-width: 0;
  }

  .target :global(.initials) {
    font-size: 9px !important;
  }

  .arrow {
    flex: none;
  }

  .target-name {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    font-size: 13px;
    font-weight: 500;
  }

  .target-meta {
    font: 11px var(--mono);
    color: var(--muted);
    white-space: nowrap;
  }

  .remove {
    position: relative;
    width: 30px;
    height: 30px;
    flex: none;
    display: flex;
    align-items: center;
    justify-content: center;
    border: 1px solid var(--line);
    border-radius: 10px;
    background: transparent;
    color: var(--muted);
  }

  .remove:hover,
  .remove:focus-visible {
    color: var(--vermilion);
    border-color: var(--vermilion);
  }

  .remove.edit:hover,
  .remove.edit:focus-visible {
    color: var(--ocean-text);
    border-color: var(--ocean-text);
  }

  .empty {
    padding: 18px 20px;
    font-size: 13px;
    color: var(--ink-soft);
  }

  .empty p {
    margin: 0;
  }

  .empty-title {
    margin-bottom: 6px !important;
    font: 18px var(--serif);
    color: var(--ink);
  }

  .steps {
    margin: 0;
    padding-left: 18px;
    display: flex;
    flex-direction: column;
    gap: 3px;
    line-height: 1.45;
  }

  .steps li::marker {
    font-family: var(--mono);
    color: var(--gold-deep);
  }

  .tiles {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(124px, 1fr));
    gap: 12px;
  }

  .tile {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 4px;
    padding: 22px 8px 14px;
    text-align: center;
  }

  .key {
    position: absolute;
    top: 12px;
    right: 10px;
    min-width: 18px;
    height: 18px;
    border-radius: 9px;
    background: #c9a04a;
    color: #2a1e06;
    font: 500 11px/18px var(--mono);
  }

  .icon {
    margin-bottom: 8px;
    line-height: 0;
    filter: drop-shadow(0 6px 8px rgba(6, 16, 9, 0.35));
  }

  .tile.dim > :not(.tile-tools) {
    opacity: 0.45;
  }

  .tile-tools {
    position: relative;
    display: flex;
    align-items: center;
    gap: 4px;
    margin-top: 10px;
  }

  .tile-tools button {
    display: flex;
    align-items: center;
    justify-content: center;
    min-width: 24px;
    height: 24px;
    padding: 0 6px;
    border: 1px solid var(--line);
    border-radius: 8px;
    background: transparent;
    color: var(--ink-soft);
  }

  .tile-tools .eye {
    font: 10px var(--mono);
    letter-spacing: 0.08em;
    text-transform: uppercase;
  }

  .tile-tools .eye[aria-pressed="false"] {
    border-color: var(--vermilion);
    color: var(--vermilion);
  }

  .tile-name {
    font-size: 14px;
    font-weight: 500;
  }

  .tags {
    display: flex;
    flex-wrap: wrap;
    justify-content: center;
    gap: 4px;
    margin-top: 6px;
  }

  .tag {
    max-width: 100%;
    padding: 1px 8px;
    overflow: hidden;
    border-radius: 999px;
    background: var(--paper-deep);
    font-size: 11px;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .badge {
    padding: 0 7px;
    border: 1px solid var(--line);
    border-radius: 999px;
    font: 10px/16px var(--mono);
    letter-spacing: 0.1em;
    text-transform: uppercase;
    color: var(--ocean-text);
  }

  .error {
    margin: 0 36px 24px;
    font-size: 13px;
    color: var(--vermilion);
  }

  .address {
    display: flex;
    gap: 8px;
    width: 100%;
  }

  .address input {
    flex: 1;
    min-width: 0;
    padding: 8px 10px;
    border: 1px solid #6e5a2c;
    border-radius: 10px;
    background: #10202d;
    color: #f2eedf;
    /* Under 16px, iOS zooms the page when the field gets focus. */
    font: 16px var(--sans);
  }

  /* Phones and narrow windows: the sidebar becomes a top bar and the two
     columns stack. */
  @media (max-width: 700px) {
    .window {
      flex-direction: column;
      height: auto;
      min-height: 100vh;
      overflow: visible;
    }

    nav {
      width: auto;
      gap: 14px;
      padding: env(safe-area-inset-top) 18px 18px;
    }

    .drag,
    .side-waves {
      display: none;
    }

    .brand {
      padding-top: 14px;
    }

    main {
      overflow: visible;
    }

    header {
      height: 200px;
    }

    .intro {
      padding: 24px 20px 0;
    }

    h1 {
      font-size: 34px;
    }

    .columns {
      grid-template-columns: minmax(0, 1fr);
      padding: 20px 20px calc(28px + env(safe-area-inset-bottom));
    }

    .error {
      margin: 0 20px 24px;
    }
  }
</style>
