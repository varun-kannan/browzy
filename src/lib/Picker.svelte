<script lang="ts">
  import { onMount } from "svelte";
  import { invoke } from "@tauri-apps/api/core";
  import { listen } from "@tauri-apps/api/event";
  import { getCurrentWindow } from "@tauri-apps/api/window";
  import BrowserIcon from "$lib/BrowserIcon.svelte";
  import type { Browser, Profile } from "$lib/types";

  // The pointer sits on this point; keep in step with ARC_CENTER in
  // src-tauri/src/place.rs.
  const CENTER = { x: 280, y: 262 };
  const WIDTH = 560;
  const HEIGHT = 520;
  const DISC_RADIUS = 118;
  const POND_RADIUS = 172;

  // Our five patterned paper bands, innermost first, stacked as a ring
  // around the pond.
  const BANDS: [number, string][] = [
    [181, "url(#leaves)"],
    [195, "#E8823A"],
    [209, "url(#ticks)"],
    [223, "#8FA58C"],
    [237, "url(#waves)"],
  ];
  const BAND_WIDTH = 14;

  // Seeded, so the ring looks the same every time the picker opens.
  function seeded(seed: number) {
    return () => {
      seed = (seed + 0x6d2b79f5) | 0;
      let t = Math.imul(seed ^ (seed >>> 15), 1 | seed);
      t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t;
      return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
    };
  }

  type Chip = { x: number; y: number; w: number; h: number; turn: number; paint: string };

  // Paper chips torn from the outer bands: packed along the ring's edge so
  // it reads ragged, then thinning into loose flecks further out.
  const chips: Chip[] = (() => {
    const random = seeded(11);
    const out: Chip[] = [];
    const edge = BANDS[BANDS.length - 1][0] + BAND_WIDTH / 2;
    for (let i = 0; i < 560; i++) {
      const angle = random() * 360;
      const drift = Math.pow(random(), 3) * 70;
      const radius = edge - 12 + drift;
      const fade = 1 - drift / 100;
      // Mostly the outer bands' own paper; a little of the inner colours
      // shows only among the far flecks.
      const outer = drift < 30 ? ["url(#waves)", "url(#waves)", "#8FA58C"] : ["url(#waves)", "#8FA58C", "url(#ticks)", "#E8823A"];
      const point = arcPoint(radius, angle);
      out.push({
        ...point,
        w: (3 + random() * 7) * fade + 1,
        h: (2 + random() * 4) * fade + 1,
        turn: angle + 90 + (random() - 0.5) * 70,
        paint: outer[Math.floor(random() * outer.length)],
      });
    }
    return out;
  })();

  let url = $state<string | null>(null);
  let browsers = $state<Browser[]>([]);
  let selected = $state(0);
  let profileChoice = $state<Record<string, number>>({});
  let remember = $state(false);
  let copied = $state(false);
  let busy = $state(false);
  let error = $state("");

  let parsed = $derived.by(() => {
    try {
      return url ? new URL(url) : null;
    } catch {
      return null;
    }
  });
  let host = $derived(parsed?.host ?? url ?? "");
  let domain = $derived(host.replace(/^www\./, ""));
  let path = $derived(parsed ? `${parsed.pathname}${parsed.search}`.replace(/^\/$/, "") : "");

  let current = $derived<Browser | undefined>(browsers[selected]);
  let profileIndex = $derived(current ? (profileChoice[current.id] ?? 0) : 0);
  let profile = $derived<Profile | null>(current?.profiles[profileIndex] ?? null);

  function arcPoint(radius: number, degrees: number) {
    const a = (degrees * Math.PI) / 180;
    return { x: CENTER.x + radius * Math.cos(a), y: CENTER.y + radius * Math.sin(a) };
  }

  function arc(radius: number, from: number, to: number): string {
    const start = arcPoint(radius, from);
    const end = arcPoint(radius, to);
    const large = to - from > 180 ? 1 : 0;
    return `M${start.x} ${start.y} A${radius} ${radius} 0 ${large} 1 ${end.x} ${end.y}`;
  }

  // Fine orbit lines laid over the ring: [radius, from, to, colour, dots].
  const ORBITS: [number, number, number, string, number[]][] = [
    [202, 198, 332, "#EDE7D2", [226, 304]],
    [252, 186, 300, "#C9A04A", [212, 268]],
    [268, 214, 354, "#EDE7D2", [330]],
  ];

  // Browsers spread evenly along the top of the circle, at most 160 degrees
  // wide, so a few browsers sit close together over the pointer.
  let discs = $derived.by(() => {
    const n = browsers.length;
    const span = Math.min(160, Math.max(0, n - 1) * 36);
    return browsers.map((browser, i) => {
      const angle = n === 1 ? 270 : 270 - span / 2 + (span * i) / (n - 1);
      const a = (angle * Math.PI) / 180;
      return { browser, ux: Math.cos(a), uy: Math.sin(a), ...arcPoint(DISC_RADIUS, angle) };
    });
  });

  async function refreshBrowsers() {
    try {
      browsers = await invoke<Browser[]>("list_browsers");
      if (selected >= browsers.length) selected = 0;
    } catch (e) {
      error = String(e);
    }
  }

  function showLink(next: string | null) {
    url = next;
    remember = false;
    copied = false;
    error = "";
    selected = 0;
    if (next) refreshBrowsers();
  }

  function moveBrowser(step: number) {
    if (browsers.length === 0) return;
    selected = (selected + step + browsers.length) % browsers.length;
  }

  function moveProfile(step: number) {
    if (!current || current.profiles.length === 0) return;
    const count = current.profiles.length;
    profileChoice[current.id] = (profileIndex + step + count) % count;
  }

  async function open(browser: Browser | undefined, chosen: Profile | null, isPrivate: boolean) {
    if (!url || !browser || busy) return;
    if (isPrivate && !browser.supports_private) return;
    busy = true;
    error = "";
    try {
      await invoke("open_link", {
        url,
        browser: browser.id,
        profile: chosen?.id ?? null,
        private: isPrivate,
        remember,
      });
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

  async function copy() {
    if (!url) return;
    try {
      await navigator.clipboard.writeText(url);
      copied = true;
    } catch (e) {
      error = String(e);
    }
  }

  function onKey(event: KeyboardEvent) {
    if (!url) return;
    const digit = /^Digit([1-9])$/.exec(event.code);
    if (event.key === "Escape") {
      dismiss();
    } else if (event.metaKey && event.key.toLowerCase() === "r") {
      remember = !remember;
    } else if (event.metaKey && event.key.toLowerCase() === "c") {
      copy();
    } else if (digit && !event.metaKey) {
      const index = Number(digit[1]) - 1;
      if (index < browsers.length) selected = index;
    } else if (event.key === "ArrowLeft") {
      moveBrowser(-1);
    } else if (event.key === "ArrowRight") {
      moveBrowser(1);
    } else if (event.key === "ArrowUp") {
      moveProfile(-1);
    } else if (event.key === "ArrowDown") {
      moveProfile(1);
    } else if (event.key === "Enter") {
      open(current, profile, event.shiftKey);
    } else {
      return;
    }
    // Also stops Cmd+R reloading the page.
    event.preventDefault();
  }

  onMount(() => {
    // Listen before asking: a link that lands between the two calls is
    // either already pending or arrives as an event, never lost.
    const stopPick = listen<string>("pick", (event) => showLink(event.payload));
    stopPick
      .then(() => invoke<string | null>("get_pending"))
      .then(showLink)
      .catch((e) => (error = String(e)));

    // Clicking anywhere else closes the picker, like a menu.
    const stopFocus = getCurrentWindow().onFocusChanged(({ payload: focused }) => {
      if (!focused && url && !busy) dismiss();
    });

    return () => {
      stopPick.then((unlisten) => unlisten());
      stopFocus.then((unlisten) => unlisten());
    };
  });
</script>

<svelte:window onkeydown={onKey} />

{#if url}
  <div class="card" style="width: {WIDTH}px; height: {HEIGHT}px">
    <svg class="layer" width={WIDTH} height={HEIGHT} aria-hidden="true">
      <defs>
        <radialGradient id="pond" cx="50%" cy="46%" r="54%">
          <stop offset="0" stop-color="#1E3A50" />
          <stop offset="0.7" stop-color="#132A3B" />
          <stop offset="1" stop-color="#091722" />
        </radialGradient>
        <filter id="chip-lift" x="-40%" y="-40%" width="180%" height="200%">
          <feDropShadow dx="0" dy="1.5" stdDeviation="1.2" flood-color="#050C12" flood-opacity="0.6" />
        </filter>
      </defs>
      <rect width={WIDTH} height={HEIGHT} filter="url(#grain)" opacity="0.45" />
      <circle cx={CENTER.x} cy={CENTER.y} r="300" fill="none" stroke="#C9A04A" stroke-width="0.8" stroke-dasharray="1 6" opacity="0.6" />

      <!-- Ring of paper bands; each casts onto the one beneath. -->
      <g fill="none" stroke-width={BAND_WIDTH}>
        {#each [...BANDS].reverse() as [radius, paint] (radius)}
          <circle cx={CENTER.x} cy={CENTER.y} r={radius} stroke={paint} filter="url(#lift)" />
        {/each}
      </g>
      <!-- Bevel: a lit inner edge and a shaded outer edge on every band. -->
      <g fill="none">
        {#each BANDS as [radius] (radius)}
          <circle cx={CENTER.x} cy={CENTER.y} r={radius - BAND_WIDTH / 2 + 0.6} stroke="#FFF6E0" stroke-width="0.9" opacity="0.35" />
          <circle cx={CENTER.x} cy={CENTER.y} r={radius + BAND_WIDTH / 2 - 0.6} stroke="#050C12" stroke-width="0.9" opacity="0.4" />
        {/each}
      </g>
      <g filter="url(#chip-lift)">
        {#each chips as chip, i (i)}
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

      <!-- The pond sits below the bands, so its rim reads as a step down. -->
      <circle cx={CENTER.x} cy={CENTER.y} r={POND_RADIUS} fill="url(#pond)" />
      <circle cx={CENTER.x} cy={CENTER.y} r={POND_RADIUS - 3} fill="none" stroke="#050C12" stroke-width="6" opacity="0.45" />
      <circle cx={CENTER.x} cy={CENTER.y} r={POND_RADIUS} fill="none" stroke="#C9A04A" stroke-width="1" />
      <circle cx={CENTER.x} cy={CENTER.y} r="146" fill="none" stroke="#EDE7D2" stroke-width="0.8" stroke-dasharray="1 5" opacity="0.6" />

      {#each ORBITS as [radius, from, to, colour, dots] (radius)}
        <path d={arc(radius, from, to)} fill="none" stroke={colour} stroke-width="1.1" />
        {#each dots as angle (angle)}
          <circle cx={arcPoint(radius, angle).x} cy={arcPoint(radius, angle).y} r="3" fill={colour} filter="url(#chip-lift)" />
        {/each}
      {/each}
      <line x1={CENTER.x} y1={CENTER.y} x2={WIDTH} y2={CENTER.y} stroke="#C9A04A" stroke-width="0.8" stroke-dasharray="1 4" opacity="0.8" />
      <line x1={CENTER.x} y1={CENTER.y} x2={CENTER.x} y2="0" stroke="#EDE7D2" stroke-width="0.6" stroke-dasharray="6 4" opacity="0.5" />
      <g stroke="#C9A04A" stroke-width="0.9" stroke-dasharray="1.5 3.5">
        {#each discs as disc (disc.browser.id)}
          <line x1={CENTER.x} y1={CENTER.y} x2={disc.x} y2={disc.y} />
        {/each}
      </g>
      <ellipse cx={CENTER.x + 3} cy={CENTER.y + 20} rx="20" ry="6" fill="#050C12" opacity="0.5" />
      <circle cx={CENTER.x} cy={CENTER.y} r="22" fill="url(#sphere)" />
      <ellipse cx={CENTER.x - 7} cy={CENTER.y - 9} rx="7" ry="4.5" fill="#FFFFFF" opacity="0.55" />
    </svg>
    <div class="legend">
      <span>Orbit · {String(browsers.length).padStart(2, "0")}</span>
      <span>←→ browser · ↑↓ profile · esc</span>
    </div>

    {#each discs as disc, i (disc.browser.id)}
      <button
        type="button"
        class="disc"
        class:active={i === selected}
        style="left: {disc.x}px; top: {disc.y}px"
        aria-label="{disc.browser.name}{i < 9 ? `, key ${i + 1}` : ''}"
        aria-pressed={i === selected}
        onclick={() => (selected = i)}
        ondblclick={() => open(disc.browser, disc.browser.profiles[profileChoice[disc.browser.id] ?? 0] ?? null, false)}
      >
        <BrowserIcon id={disc.browser.id} name={disc.browser.name} size={i === selected ? 52 : 36} />
        {#if i < 9}<span class="key">{i + 1}</span>{/if}
        <span
          class="tag"
          style="left: calc(50% + {disc.ux * ((i === selected ? 41 : 29) + 46)}px); top: calc(50% + {disc.uy * ((i === selected ? 41 : 29) + 30)}px)"
        >
          {disc.browser.name}
        </span>
      </button>
    {/each}


    <section class="pill" style="top: {CENTER.y + 30}px" aria-label="Open {host}">
      <svg class="layer" width="480" height="240" aria-hidden="true">
        <rect width="480" height="240" filter="url(#fibre)" opacity="0.6" />
      </svg>
      <div class="pill-body">
        <div class="site">
          <span class="host">{host}</span>
          <span class="path" title={url}>{path}</span>
          <button type="button" class="icon-button" aria-label="Copy link" onclick={copy}>
            {#if copied}
              <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" aria-hidden="true"><path d="M5 12l5 5 9-10" /></svg>
            {:else}
              <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.6" aria-hidden="true"><rect x="9" y="9" width="11" height="11" rx="2" /><path d="M5 15V5a1 1 0 0 1 1-1h10" /></svg>
            {/if}
          </button>
        </div>
        <div class="rule"></div>

        {#if current}
          <div class="chips">
            {#if current.profiles.length === 0}
              <button type="button" class="chip primary" onclick={() => open(current, null, false)}>Open ↵</button>
            {:else}
              {#each current.profiles as p, i (p.id)}
                <button
                  type="button"
                  class="chip"
                  class:primary={i === profileIndex}
                  onclick={() => open(current, p, false)}
                  onfocus={() => (profileChoice[current.id] = i)}
                >
                  {p.name}{i === profileIndex ? " ↵" : ""}
                </button>
              {/each}
            {/if}
            {#if current.supports_private}
              <button type="button" class="chip private" onclick={() => open(current, profile, true)}>Private ⇧↵</button>
            {/if}
          </div>
        {/if}

        <div class="foot">
          <button
            type="button"
            class="switch"
            role="switch"
            aria-checked={remember}
            onclick={() => (remember = !remember)}
          >
            <span class="track" class:on={remember}><span class="thumb"></span></span>
            Always open {domain} here ⌘R
          </button>
        </div>

        {#if error}
          <p class="error" role="alert">{error}</p>
        {/if}
      </div>
    </section>
  </div>
{/if}

<style>
  .card {
    position: relative;
    overflow: hidden;
    border-radius: 32px;
    background: #142838;
    box-shadow: inset 0 1px 0 #2f4a60, inset 0 0 0 1px rgba(201, 160, 74, 0.25);
  }

  .legend {
    position: absolute;
    top: 18px;
    left: 26px;
    right: 26px;
    display: flex;
    justify-content: space-between;
    font: 11px var(--mono);
    letter-spacing: 0.12em;
    text-transform: uppercase;
    color: #c9a04a;
    pointer-events: none;
  }

  .legend span {
    padding: 3px 8px;
    border-radius: 6px;
    background: rgba(20, 40, 56, 0.88);
  }

  .layer {
    position: absolute;
    inset: 0;
    pointer-events: none;
  }

  .disc {
    position: absolute;
    transform: translate(-50%, -50%);
    width: 58px;
    height: 58px;
    padding: 0;
    border: 0;
    border-radius: 50%;
    background: radial-gradient(circle at 35% 30%, #fffcf2, #ece5cf 55%, #a99c78);
    box-shadow:
      inset 0 -6px 10px rgba(60, 48, 20, 0.35),
      inset 0 3px 4px rgba(255, 255, 255, 0.7),
      0 10px 14px -4px rgba(3, 8, 12, 0.7),
      0 2px 3px rgba(3, 8, 12, 0.5);
    display: flex;
    align-items: center;
    justify-content: center;
    transition: width 0.15s ease-out, height 0.15s ease-out;
  }

  .disc.active {
    width: 82px;
    height: 82px;
    background: radial-gradient(circle at 35% 28%, #f5856a, #d9412b 50%, #8a2416);
    box-shadow:
      inset 0 -8px 14px rgba(70, 12, 4, 0.45),
      inset 0 4px 6px rgba(255, 220, 200, 0.55),
      0 14px 20px -6px rgba(3, 8, 12, 0.8),
      0 3px 4px rgba(3, 8, 12, 0.5);
    outline: 1.2px solid #c9a04a;
    outline-offset: 5px;
  }

  .disc:hover {
    z-index: 2;
  }

  /* The token is already a sphere; fallback initials sit straight on it. */
  .disc :global(.initials) {
    background: none;
  }

  .disc.active :global(.initials) {
    color: #fff1ea;
  }

  /* The full name slides out of the token along its orbit line. */
  .tag {
    position: absolute;
    transform: translate(-50%, -50%) scale(0.6);
    opacity: 0;
    padding: 5px 12px;
    border-radius: 999px;
    background: #f2eedf;
    border: 1px solid #c9a04a;
    color: #142838;
    font: 500 12px var(--sans);
    white-space: nowrap;
    box-shadow: 0 4px 10px rgba(10, 22, 32, 0.35);
    pointer-events: none;
    transition: opacity 0.15s ease-out, transform 0.18s ease-out;
  }

  .disc:hover .tag,
  .disc:focus-visible .tag,
  .disc.active .tag {
    opacity: 1;
    transform: translate(-50%, -50%) scale(1);
  }

  .disc:focus-visible {
    outline: 2px solid #f2eedf;
    outline-offset: 4px;
  }

  .key {
    position: absolute;
    top: -4px;
    right: -4px;
    min-width: 18px;
    height: 18px;
    border-radius: 9px;
    background: #c9a04a;
    color: #2a1e06;
    font: 500 11px/18px var(--mono);
  }

  .pill {
    position: absolute;
    left: 40px;
    width: 480px;
    overflow: hidden;
    border-radius: 28px;
    background: #f2eedf;
    color: #142838;
    box-shadow:
      inset 0 1px 0 #fffdf5,
      inset 0 -1px 0 #cfc8ae,
      0 18px 30px rgba(5, 12, 18, 0.5);
  }

  .pill-body {
    position: relative;
    display: flex;
    flex-direction: column;
    gap: 12px;
    padding: 18px 22px 16px;
  }

  .site {
    display: flex;
    align-items: baseline;
    gap: 10px;
    min-width: 0;
  }

  .host {
    font: 24px var(--serif);
    white-space: nowrap;
  }

  .path {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    font: 12px var(--mono);
    color: #5f5e48;
  }

  .icon-button {
    align-self: center;
    width: 32px;
    height: 32px;
    flex: none;
    display: flex;
    align-items: center;
    justify-content: center;
    border: 1px solid #c9bfa0;
    border-radius: 10px;
    background: transparent;
    color: #142838;
  }

  .rule {
    height: 1px;
    background: #c9a04a;
  }

  .chips {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
  }

  .chip {
    height: 36px;
    padding: 0 16px;
    border: 1px solid #142838;
    border-radius: 18px;
    background: transparent;
    color: #142838;
    font-size: 14px;
  }

  .chip.primary {
    border-color: transparent;
    background: #d9412b;
    color: #fff1ea;
    font-weight: 500;
    box-shadow: inset 0 1px 0 #f07a60, 0 3px 0 #9e2a18;
  }

  .chip.private {
    border-color: transparent;
    background: #2d5f86;
    color: #eaf2f8;
    font-weight: 500;
    box-shadow: inset 0 1px 0 #4f84ae, 0 3px 0 #1b3e5a;
  }

  .chip:focus-visible,
  .icon-button:focus-visible,
  .switch:focus-visible {
    outline: 2px solid #2d5f86;
    outline-offset: 2px;
  }

  .foot {
    display: flex;
    align-items: center;
    gap: 10px;
    font: 11px var(--mono);
    color: #4d4c38;
  }

  .switch {
    display: flex;
    align-items: center;
    gap: 8px;
    min-width: 0;
    padding: 0;
    border: 0;
    background: none;
    color: inherit;
    font: inherit;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .track {
    position: relative;
    flex: none;
    width: 32px;
    height: 18px;
    border-radius: 9px;
    background: #c9bfa0;
    transition: background 0.15s;
  }

  .track.on {
    background: #183c2e;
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

  .error {
    margin: 0;
    font-size: 12px;
    color: #a3281a;
  }
</style>
