<script lang="ts">
  import { onMount } from "svelte";
  import { invoke } from "@tauri-apps/api/core";
  import { listen } from "@tauri-apps/api/event";
  import { getCurrentWindow } from "@tauri-apps/api/window";
  import BrowserIcon from "$lib/BrowserIcon.svelte";
  import OrbitLogo from "$lib/OrbitLogo.svelte";
  import { PAPERS, chips, polar, relief } from "$lib/relief";
  import type { Browser, Rule, Target } from "$lib/types";

  let browsers = $state<Browser[]>([]);
  let rules = $state<Rule[]>([]);
  let error = $state("");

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
      [browsers, rules] = await Promise.all([
        invoke<Browser[]>("list_browsers"),
        invoke<Rule[]>("list_rules"),
      ]);
    } catch (e) {
      error = String(e);
    }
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
    const stopFocus = getCurrentWindow().onFocusChanged(({ payload: focused }) => {
      if (focused) refresh();
    });
    return () => {
      stopRules.then((unlisten) => unlisten());
      stopFocus.then((unlisten) => unlisten());
    };
  });
</script>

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
    <p class="how">
      Set Browzy as your default browser in System Settings › Desktop &amp; Dock. Every link you click then comes here first.
    </p>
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
        <rect width="100%" height="100%" fill="#142838" />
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
        </div>
        {#if rules.length === 0}
          <div class="empty paper">
            <div>
              <p class="empty-title">No rules yet</p>
              <ol class="steps">
                <li>Click any link and the picker opens.</li>
                <li>Choose a browser and profile.</li>
                <li>Turn on <strong>Always open here</strong> (⌘R) and that site skips the picker next time.</li>
              </ol>
            </div>
          </div>
        {:else}
          <ul class="rules">
            {#each rules as rule (rule.domain)}
              {@const browser = browserOf(rule.target)}
              {@const profile = profileName(rule.target)}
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
                <button type="button" class="remove" aria-label="Remove rule for {rule.domain}" onclick={() => deleteRule(rule.domain)}>
                  <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" aria-hidden="true"><path d="M6 6l12 12M18 6L6 18" /></svg>
                </button>
              </li>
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
            <li class="tile paper">
              {#if i < 9}<span class="key" title="Press {i + 1} in the picker">{i + 1}</span>{/if}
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

  .how {
    position: relative;
    margin: 0;
    padding-top: 14px;
    border-top: 1px solid #6e5a2c;
    font: 12px/1.6 var(--mono);
    color: #a9b6c2;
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
    color: #f2eedf;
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
    color: #c9a04a;
  }

  h1 {
    margin: 0;
    font: 400 44px/1.05 var(--serif);
  }

  .intro p {
    margin: 0;
    max-width: 340px;
    font-size: 14px;
    color: #a9b6c2;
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

  /* A strip of patterned paper down the left edge: moss for a normal
     window, waves for a private one. */
  .strip {
    position: absolute;
    left: 0;
    top: 0;
    bottom: 0;
    width: 8px;
    background: #2b5232;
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
    background: radial-gradient(circle at 35% 30%, #3f6b3d, #1d4630 70%, #12301f);
    box-shadow: inset 0 1px 2px rgba(255, 255, 255, 0.25), 0 3px 6px -2px rgba(6, 16, 9, 0.6);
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
</style>
