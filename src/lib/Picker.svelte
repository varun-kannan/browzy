<script lang="ts">
  import { onMount } from "svelte";
  import { invoke } from "@tauri-apps/api/core";
  import { listen } from "@tauri-apps/api/event";
  import { LogicalPosition } from "@tauri-apps/api/dpi";
  import { getCurrentWindow } from "@tauri-apps/api/window";
  import BrowserIcon from "$lib/BrowserIcon.svelte";
  import { IS_LINUX, IS_MAC, MOD_LABEL, type Browser, type Pick, type Profile } from "$lib/types";
  import { PAPERS, PAPER_CHIPS_FAR, PAPER_CHIPS_NEAR, chips, relief, stack } from "$lib/relief";

  // The pointer sits on the sphere; keep in step with ARC_CENTER in
  // src-tauri/src/place.rs. The sphere sits at the left and the ring of
  // papers opens to the right.
  const CENTER = { x: 48, y: 240 };
  const WIDTH = 660;
  const HEIGHT = 480;
  const DISC_RADIUS = 186;
  const POND_RADIUS = 140;

  const RING = PAPERS.map((paper) => ({ ...paper, width: 16 }));
  const BANDS = stack(POND_RADIUS, RING);
  const OUTER_EDGE = POND_RADIUS + RING.reduce((sum, band) => sum + band.width, 0);

  // Slats of uneven height make the ring read as raised, like a relief map.
  const slats = relief({
    cx: CENTER.x,
    cy: CENTER.y,
    bands: BANDS,
    from: -90,
    to: 90,
    step: 3,
    minHeight: 2,
    maxHeight: 8,
    seed: 5,
  });

  // Torn paper crumbling off the outer edge and scattering to the right.
  const torn = chips({
    cx: CENTER.x,
    cy: CENTER.y,
    edge: OUTER_EDGE,
    from: -96,
    to: 96,
    count: 820,
    spread: 110,
    size: 7,
    near: PAPER_CHIPS_NEAR,
    far: PAPER_CHIPS_FAR,
    seed: 11,
  });

  // Ruler ticks down the flat edge, every 8px, longer every fifth.
  const RULER = Array.from({ length: 59 }, (_, i) => ({ y: 8 + i * 8, long: i % 5 === 0 }));

  let url = $state<string | null>(null);
  let flipped = $state(false);
  // Moving the window by its card. macOS and Windows hand the move to the
  // system, which keeps focus on the picker. On Linux an X11 window manager
  // may take focus for a move it runs, which would read as "clicked
  // elsewhere" and close the picker, so there the picker moves itself: the
  // card holds the pointer and the window follows it. Wayland compositors
  // ignore the new position: the calls are still sent while dragging, but
  // have no effect and the picker stays put.
  let press: { x: number; y: number; origin: LogicalPosition | null } | null = null;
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
  let isFile = $derived(parsed?.protocol === "file:");
  let host = $derived(isFile ? "Local page" : (parsed?.host ?? url ?? ""));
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
    [186, -84, 84, "#EDE7D2", [-52, 30]],
    [232, -70, 64, "#EDE7D2", [-20, 44]],
    [248, -56, 80, "#C9A04A", [-38, 12, 66]],
  ];

  // Browsers spread evenly down the half circle, top to bottom, at most 124
  // degrees, so a few browsers sit close together beside the pointer.
  let discs = $derived.by(() => {
    const n = browsers.length;
    const span = Math.min(124, Math.max(0, n - 1) * 31);
    return browsers.map((browser, i) => {
      const angle = n === 1 ? 0 : -span / 2 + (span * i) / (n - 1);
      return { browser, ...arcPoint(DISC_RADIUS, angle) };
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

  function showLink(next: Pick | null) {
    url = next?.url ?? null;
    flipped = next?.flipped ?? false;
    remember = false;
    copied = false;
    press = null;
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

  async function onCardDown(event: PointerEvent) {
    const target = event.target;
    if (event.button !== 0 || !(target instanceof Element) || target.closest("button")) return;
    const win = getCurrentWindow();
    try {
      if (!IS_LINUX) return await win.startDragging();
      if (event.currentTarget instanceof Element) event.currentTarget.setPointerCapture(event.pointerId);
      const current: NonNullable<typeof press> = { x: event.screenX, y: event.screenY, origin: null };
      press = current;
      const [position, scale] = await Promise.all([win.outerPosition(), win.scaleFactor()]);
      current.origin = position.toLogical(scale);
    } catch (e) {
      press = null;
      error = String(e);
    }
  }

  function onPointerMove(event: PointerEvent) {
    if (!press?.origin || event.buttons === 0) return;
    const x = press.origin.x + event.screenX - press.x;
    const y = press.origin.y + event.screenY - press.y;
    getCurrentWindow()
      .setPosition(new LogicalPosition(x, y))
      .catch((e) => (error = String(e)));
  }

  function onKey(event: KeyboardEvent) {
    if (!url) return;
    const digit = /^Digit([1-9])$/.exec(event.code);
    const mod = IS_MAC ? event.metaKey : event.ctrlKey;
    if (event.key === "Escape") {
      dismiss();
    } else if (mod && event.key.toLowerCase() === "r" && !isFile) {
      event.preventDefault();
      remember = !remember;
    } else if (mod && event.key.toLowerCase() === "c") {
      copy();
    } else if (digit && !mod) {
      const index = Number(digit[1]) - 1;
      if (index < browsers.length) selected = index;
    } else if (event.key === "ArrowUp") {
      moveBrowser(-1);
    } else if (event.key === "ArrowDown") {
      moveBrowser(1);
    } else if (event.key === "ArrowLeft") {
      moveProfile(-1);
    } else if (event.key === "ArrowRight") {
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
    const stopPick = listen<Pick>("pick", (event) => showLink(event.payload));
    stopPick
      .then(() => invoke<Pick | null>("get_pending"))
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
  <div
    class="card"
    class:flipped
    style="width: {WIDTH}px; height: {HEIGHT}px"
    onpointerdown={onCardDown}
    onpointermove={onPointerMove}
    onpointerup={() => (press = null)}
    onpointercancel={() => (press = null)}
    role="presentation"
  >
    <svg class="layer" width={WIDTH} height={HEIGHT} aria-hidden="true">
      <defs>
        <radialGradient id="pond" gradientUnits="userSpaceOnUse" cx={CENTER.x} cy={CENTER.y} r={POND_RADIUS}>
          <stop offset="0" stop-color="#21405A" />
          <stop offset="0.7" stop-color="#132A3B" />
          <stop offset="1" stop-color="#091722" />
        </radialGradient>
        <filter id="chip-lift" x="-40%" y="-40%" width="180%" height="200%">
          <feDropShadow dx="0.5" dy="2" stdDeviation="1.2" flood-color="#050C12" flood-opacity="0.55" />
        </filter>
        <filter id="slat-shade" x="-5%" y="-5%" width="115%" height="115%">
          <feDropShadow dx="2" dy="4" stdDeviation="3" flood-color="#050C12" flood-opacity="0.5" />
        </filter>
      </defs>
      <!-- Mirrored near the right screen edge, so the ring opens leftward. -->
      <g transform={flipped ? `translate(${WIDTH} 0) scale(-1 1)` : undefined}>
      <rect width={WIDTH} height={HEIGHT} filter="url(#fibre)" opacity="0.5" />
      <rect width={WIDTH} height={HEIGHT} filter="url(#grain)" opacity="0.35" />

      <!-- Relief ring: each slat's side is drawn first, offset down by its
           height, then its top face. -->
      <g filter="url(#slat-shade)">
        {#each slats as slat, i (i)}
          <path d={slat.d} fill={slat.side} transform="translate(0 {slat.height})" />
          <path d={slat.d} fill={slat.side} transform="translate(0 {slat.height / 2})" />
          <path d={slat.d} fill={slat.paint} />
        {/each}
      </g>
      <g filter="url(#chip-lift)">
        {#each torn as chip, i (i)}
          <rect
            x={chip.x - chip.w / 2}
            y={chip.y - chip.h / 2}
            width={chip.w}
            height={chip.h}
            rx={Math.min(chip.w, chip.h) / 2.5}
            fill={chip.paint}
            transform="rotate({chip.turn} {chip.x} {chip.y})"
          />
        {/each}
      </g>

      <!-- The half pond sits below the ring, so its rim reads as a step down. -->
      <path d="M{CENTER.x} {CENTER.y - POND_RADIUS} A{POND_RADIUS} {POND_RADIUS} 0 0 1 {CENTER.x} {CENTER.y + POND_RADIUS}Z" fill="url(#pond)" />
      <path d="M{CENTER.x} {CENTER.y - POND_RADIUS + 3} A{POND_RADIUS - 3} {POND_RADIUS - 3} 0 0 1 {CENTER.x} {CENTER.y + POND_RADIUS - 3}" fill="none" stroke="#050C12" stroke-width="6" opacity="0.4" />
      <path d="M{CENTER.x} {CENTER.y - 112} A112 112 0 0 1 {CENTER.x} {CENTER.y + 112}" fill="none" stroke="#EDE7D2" stroke-width="0.8" stroke-dasharray="1 5" opacity="0.5" />

      {#each ORBITS as [radius, from, to, colour, dots] (radius)}
        <path d={arc(radius, from, to)} fill="none" stroke={colour} stroke-width="1" opacity="0.9" />
        {#each dots as angle (angle)}
          <circle cx={arcPoint(radius, angle).x} cy={arcPoint(radius, angle).y} r="2.6" fill={colour} filter="url(#chip-lift)" />
        {/each}
      {/each}

      <!-- The flat edge: a gold rule with ruler ticks, and the dotted axis. -->
      <line x1={CENTER.x} y1="0" x2={CENTER.x} y2={HEIGHT} stroke="#C9A04A" stroke-width="1" />
      <g stroke="#EDE7D2" stroke-width="0.8" opacity="0.75">
        {#each RULER as tick (tick.y)}
          <line x1={CENTER.x} y1={tick.y} x2={CENTER.x + (tick.long ? 9 : 5)} y2={tick.y} />
        {/each}
      </g>
      <line x1={CENTER.x} y1={CENTER.y} x2={WIDTH} y2={CENTER.y} stroke="#EDE7D2" stroke-width="0.7" stroke-dasharray="2 4" opacity="0.6" />
      <g stroke="#C9A04A" stroke-width="0.9" stroke-dasharray="1.5 3.5">
        {#each discs as disc (disc.browser.id)}
          <line x1={CENTER.x} y1={CENTER.y} x2={disc.x} y2={disc.y} />
        {/each}
      </g>
      <ellipse cx={CENTER.x + 6} cy={CENTER.y + 22} rx="22" ry="6" fill="#050C12" opacity="0.45" />
      <circle cx={CENTER.x} cy={CENTER.y} r="24" fill="url(#sphere)" />
      <ellipse cx={CENTER.x - 8} cy={CENTER.y - 10} rx="7.5" ry="5" fill="#FFFFFF" opacity="0.55" />
      </g>
    </svg>
    <div class="legend top">
      <span>Orbit · {String(browsers.length).padStart(2, "0")}</span>
      <span>{host}</span>
    </div>
    <div class="legend bottom">
      <span>↑↓ browser</span>
      <span>←→ profile · esc</span>
    </div>

    {#each discs as disc, i (disc.browser.id)}
      <button
        type="button"
        class="disc"
        class:active={i === selected}
        style="left: {flipped ? WIDTH - disc.x : disc.x}px; top: {disc.y}px"
        aria-label="{disc.browser.name}{i < 9 ? `, key ${i + 1}` : ''}"
        aria-pressed={i === selected}
        onclick={() => (selected = i)}
        ondblclick={() => open(disc.browser, disc.browser.profiles[profileChoice[disc.browser.id] ?? 0] ?? null, false)}
      >
        <BrowserIcon id={disc.browser.id} name={disc.browser.name} size={i === selected ? 52 : 36} />
        {#if i < 9}<span class="key">{i + 1}</span>{/if}
        <span
          class="tag"
          style="{flipped ? 'right' : 'left'}: calc(50% + {i === selected ? 50 : 36}px)"
        >
          {disc.browser.name}
        </span>
      </button>
    {/each}


    <section class="pill" aria-label="Open {host}">
      <svg class="layer" width="300" height="320" aria-hidden="true">
        <rect width="300" height="320" filter="url(#fibre)" opacity="0.6" />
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
          {#if !isFile}
          <button
            type="button"
            class="switch"
            role="switch"
            aria-checked={remember}
            onclick={() => (remember = !remember)}
          >
            <span class="track" class:on={remember}><span class="thumb"></span></span>
            Always open {domain} here {MOD_LABEL}R
          </button>
          {/if}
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

  /* Mono captions in the right margin, like the figures in the reference. */
  .legend {
    position: absolute;
    right: 28px;
    width: 296px;
    display: flex;
    flex-direction: column;
    gap: 3px;
    font: 11px/1.4 var(--mono);
    letter-spacing: 0.12em;
    text-transform: uppercase;
    color: #c9a04a;
    pointer-events: none;
  }

  .legend span {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .legend.top {
    top: 26px;
  }

  .legend.bottom {
    bottom: 24px;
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

  /* The full name slides out to the right of the token, into the open side
     of the ring. */
  .tag {
    position: absolute;
    top: 50%;
    transform: translate(-8px, -50%) scale(0.6);
    transform-origin: left center;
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
    transform: translate(0, -50%) scale(1);
  }

  .flipped .tag {
    transform: translate(8px, -50%) scale(0.6);
    transform-origin: right center;
  }

  .flipped .disc:hover .tag,
  .flipped .disc:focus-visible .tag,
  .flipped .disc.active .tag {
    transform: translate(0, -50%) scale(1);
  }

  .flipped .legend {
    right: auto;
    left: 28px;
  }

  .flipped .pill {
    right: auto;
    left: 20px;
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
    top: 50%;
    right: 20px;
    width: 300px;
    transform: translateY(-50%);
    overflow: hidden;
    border-radius: 28px;
    background: #f2eedf;
    color: #142838;
    box-shadow:
      inset 0 1px 0 #fffdf5,
      inset 0 -1px 0 #cfc8ae,
      0 18px 30px rgba(5, 12, 18, 0.35),
      0 3px 6px rgba(5, 12, 18, 0.25);
  }

  .pill-body {
    position: relative;
    display: flex;
    flex-direction: column;
    gap: 12px;
    padding: 18px 22px 16px;
  }

  .site {
    display: grid;
    grid-template-columns: minmax(0, 1fr) auto;
    column-gap: 10px;
    align-items: center;
  }

  .host {
    overflow: hidden;
    text-overflow: ellipsis;
    font: 22px var(--serif);
    white-space: nowrap;
  }

  .path {
    grid-column: 1;
    grid-row: 2;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    font: 12px var(--mono);
    color: #5f5e48;
  }

  .icon-button {
    grid-column: 2;
    grid-row: 1 / span 2;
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
