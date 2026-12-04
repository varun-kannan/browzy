export type Profile = { id: string; name: string };

export type Browser = {
  id: string;
  name: string;
  engine: "chromium" | "gecko" | "dia" | "plain";
  supports_private: boolean;
  profiles: Profile[];
  /** Left out of the picker; Home still lists it. */
  hidden: boolean;
};

export type Target = { browser: string; profile: string | null; private: boolean };

export type Rule = { domain: string; target: Target };

/** A link waiting in the picker; `flipped` means the ring opens leftward. */
export type Pick = { url: string; flipped: boolean };

/** macOS uses ⌘ for shortcuts; Windows and Linux use Ctrl. */
export const IS_MAC = typeof navigator !== "undefined" && /Mac/.test(navigator.userAgent);
export const MOD_LABEL = IS_MAC ? "⌘" : "Ctrl+";
