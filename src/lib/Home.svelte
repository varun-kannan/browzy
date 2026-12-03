<script lang="ts">
  import { onMount } from "svelte";
  import { invoke } from "@tauri-apps/api/core";
  import { listen } from "@tauri-apps/api/event";
  import { getCurrentWindow } from "@tauri-apps/api/window";
  import BrowserIcon from "$lib/BrowserIcon.svelte";
  import OrbitLogo from "$lib/OrbitLogo.svelte";
  import type { Browser, Rule, Target } from "$lib/types";

  let browsers = $state<Browser[]>([]);
  let rules = $state<Rule[]>([]);
  let error = $state("");

  function targetLabel(target: Target): string {
    const browser = browsers.find((b) => b.id === target.browser);
    const profile = browser?.profiles.find((p) => p.id === target.profile);
    const name = browser?.name ?? target.browser;
    const base = profile ? `${name} · ${profile.name}` : name;
    return target.private ? `${base} · private` : base;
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
      <svg width="240" height="120" viewBox="0 0 240 120" aria-hidden="true">
        <path d="M-10 40 C40 0 90 40 140 10 S220 -10 250 0 V130 H-10Z" fill="url(#deep-waves)" />
        <path d="M-10 80 C50 50 100 90 160 60 S230 50 250 55 V130 H-10Z" fill="url(#waves)" filter="url(#lift)" />
      </svg>
    </div>
  </nav>

  <main>
    <header data-tauri-drag-region>
      <svg class="layer" viewBox="0 0 884 230" preserveAspectRatio="xMaxYMax slice" aria-hidden="true">
        <rect width="884" height="230" fill="#DCD8C4" />
        <rect width="884" height="230" filter="url(#grain)" opacity="0.4" />
        <g fill="none" stroke="#C9A04A" stroke-width="1">
          <circle cx="700" cy="96" r="58" />
          <circle cx="700" cy="96" r="86" stroke-dasharray="2 5" />
          <circle cx="700" cy="96" r="116" />
        </g>
        <line x1="700" y1="96" x2="884" y2="40" stroke="#C9A04A" stroke-width="0.8" stroke-dasharray="2 3" />
        <circle cx="812" cy="62" r="3" fill="#C9A04A" />
        <circle cx="700" cy="96" r="30" fill="url(#sphere)" filter="url(#lift)" />
        <path d="M0 170 C120 120 220 150 330 140 C450 128 520 90 640 120 C730 142 810 120 884 104 V230 H0Z" fill="url(#deep-waves)" filter="url(#lift)" />
        <path d="M0 190 C140 160 260 186 380 172 C500 158 600 140 720 162 C800 176 850 166 884 158 V230 H0Z" fill="url(#waves)" filter="url(#lift)" />
        <path d="M520 230 C560 196 610 176 680 186 C740 194 790 214 820 230Z" fill="url(#leaves)" filter="url(#lift)" />
        <path d="M0 214 C160 196 300 214 460 206 C600 200 760 212 884 204 V230 H0Z" fill="#8FA58C" filter="url(#lift)" />
      </svg>
      <div class="intro">
        <div class="eyebrow">Rules · {rules.length}</div>
        <h1>Where links go</h1>
        <p>Sites with a rule open straight away. Everything else shows the picker.</p>
      </div>
    </header>

    <div class="columns">
      <section>
        <div class="heading">
          <h2>Rules</h2>
          <span class="hair"></span>
        </div>
        {#if rules.length === 0}
          <div class="empty">
            <p class="empty-title">No rules yet</p>
            <p>Turn on "Always open here" in the picker and that site skips the picker next time.</p>
          </div>
        {:else}
          {#each rules as rule (rule.domain)}
            <div class="rule-card">
              <span class="bar" class:private={rule.target.private}></span>
              <div class="rule-text">
                <div class="domain">{rule.domain}</div>
                <div class="sub">and subdomains</div>
              </div>
              <span class="target" class:private={rule.target.private}>{targetLabel(rule.target)}</span>
              <button type="button" class="remove" aria-label="Remove rule for {rule.domain}" onclick={() => deleteRule(rule.domain)}>
                <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" aria-hidden="true"><path d="M6 6l12 12M18 6L6 18" /></svg>
              </button>
            </div>
          {/each}
        {/if}
      </section>

      <section>
        <div class="heading">
          <h2>Browsers</h2>
          <span class="hair"></span>
          <span class="count">{browsers.length} found</span>
        </div>
        <div class="tiles">
          {#each browsers as browser (browser.id)}
            <div class="tile">
              <BrowserIcon id={browser.id} name={browser.name} size={48} />
              <div class="tile-name">{browser.name}</div>
              <div class="sub">{profileCount(browser)}{browser.supports_private ? " · private" : ""}</div>
            </div>
          {/each}
        </div>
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
    height: 230px;
    overflow: hidden;
  }

  .intro {
    position: relative;
    padding: 34px 36px 0;
    display: flex;
    flex-direction: column;
    gap: 6px;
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
    max-width: 380px;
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

  .rule-card,
  .tile,
  .empty {
    border-radius: 16px;
    background: var(--ivory);
    box-shadow: inset 0 1px 0 rgba(255, 253, 245, 0.6), 0 4px 10px rgba(20, 40, 56, 0.14);
  }

  .rule-card {
    display: flex;
    align-items: center;
    gap: 14px;
    padding: 14px 16px;
  }

  .bar {
    width: 10px;
    height: 38px;
    flex: none;
    border-radius: 5px;
    background: var(--vermilion);
  }

  .bar.private {
    background: var(--ocean);
  }

  .rule-text {
    flex: 1;
    min-width: 0;
  }

  .domain {
    font: 17px var(--serif);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .target {
    font-size: 13px;
  }

  .target.private {
    color: var(--ocean-text);
  }

  .remove {
    width: 32px;
    height: 32px;
    flex: none;
    display: flex;
    align-items: center;
    justify-content: center;
    border: 1px solid var(--line);
    border-radius: 10px;
    background: transparent;
    color: var(--muted);
  }

  .remove:hover {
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
    margin-bottom: 4px !important;
    font: 18px var(--serif);
    color: var(--ink);
  }

  .tiles {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(118px, 1fr));
    gap: 12px;
  }

  .tile {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 6px;
    padding: 14px 6px;
    text-align: center;
  }

  .tile-name {
    font-size: 13px;
  }

  .error {
    margin: 0 36px 24px;
    font-size: 13px;
    color: var(--vermilion);
  }
</style>
