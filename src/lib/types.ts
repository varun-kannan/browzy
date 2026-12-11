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

const AGENT = typeof navigator !== "undefined" ? navigator.userAgent : "";
// iPadOS reports a Mac user agent, so a Mac agent with touch counts as iOS.
const IPAD = /Macintosh/.test(AGENT) && typeof navigator !== "undefined" && navigator.maxTouchPoints > 1;
export const IS_IOS = /iPhone|iPad|iPod/.test(AGENT) || IPAD;
export const IS_ANDROID = /Android/.test(AGENT);
/** Phones and tablets have one window, so the picker is a sheet in it. */
export const IS_MOBILE = IS_IOS || IS_ANDROID;

/** macOS uses ⌘ for shortcuts; Windows and Linux use Ctrl. iOS agents also
 * say "Mac OS X", so they are ruled out. */
export const IS_MAC = /Mac/.test(AGENT) && !IS_IOS;
export const IS_LINUX = /Linux/.test(AGENT) && !IS_ANDROID;
export const MOD_LABEL = IS_MAC ? "⌘" : "Ctrl+";
