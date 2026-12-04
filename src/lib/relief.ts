// Geometry for the raised, textured rings used by the picker and the logo:
// bands cut into slats of uneven height, like a relief map, with torn
// chips scattered past the outer edge. Pure functions, so the app and the
// icon script draw the same shapes.

export type Band = { radius: number; width: number; paint: string; side: string };

export type Slat = { d: string; paint: string; side: string; height: number; depth: number };

export type Chip = { x: number; y: number; w: number; h: number; turn: number; paint: string };

// Seeded, so a ring looks the same every time it is drawn.
export function seeded(seed: number): () => number {
  return () => {
    seed = (seed + 0x6d2b79f5) | 0;
    let t = Math.imul(seed ^ (seed >>> 15), 1 | seed);
    t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t;
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}

export function polar(cx: number, cy: number, radius: number, degrees: number) {
  const a = (degrees * Math.PI) / 180;
  return { x: cx + radius * Math.cos(a), y: cy + radius * Math.sin(a) };
}

const round = (n: number) => Math.round(n * 100) / 100;

/** A ring segment between two radii and two angles (degrees, clockwise). */
export function sector(cx: number, cy: number, inner: number, outer: number, from: number, to: number): string {
  const a = polar(cx, cy, outer, from);
  const b = polar(cx, cy, outer, to);
  const c = polar(cx, cy, inner, to);
  const d = polar(cx, cy, inner, from);
  const large = to - from > 180 ? 1 : 0;
  return (
    `M${round(a.x)} ${round(a.y)} A${outer} ${outer} 0 ${large} 1 ${round(b.x)} ${round(b.y)} ` +
    `L${round(c.x)} ${round(c.y)} A${inner} ${inner} 0 ${large} 0 ${round(d.x)} ${round(d.y)}Z`
  );
}

export type ReliefOptions = {
  cx: number;
  cy: number;
  bands: Band[];
  from: number;
  to: number;
  /** Angle each slat covers, in degrees. */
  step: number;
  /** Slat heights run from minHeight to maxHeight. */
  minHeight: number;
  maxHeight: number;
  seed: number;
};

/**
 * Slats in drawing order: the ones lower on screen come last, so each
 * slat's raised side is covered by whatever stands in front of it.
 */
export function relief(o: ReliefOptions): Slat[] {
  const random = seeded(o.seed);
  const gap = Math.min(0.4, o.step * 0.12);
  const slats: Slat[] = [];
  for (const band of o.bands) {
    const inner = band.radius - band.width / 2;
    const outer = band.radius + band.width / 2;
    for (let a = o.from; a < o.to - 0.001; a += o.step) {
      const end = Math.min(a + o.step, o.to);
      const mid = polar(o.cx, o.cy, band.radius, (a + end) / 2);
      slats.push({
        d: sector(o.cx, o.cy, inner, outer, a + gap / 2, end - gap / 2),
        paint: band.paint,
        side: band.side,
        height: round(o.minHeight + random() * (o.maxHeight - o.minHeight)),
        depth: mid.y,
      });
    }
  }
  return slats.sort((p, q) => p.depth - q.depth);
}

export type ChipOptions = {
  cx: number;
  cy: number;
  /** Radius of the ring's outer edge, where chips are densest. */
  edge: number;
  from: number;
  to: number;
  count: number;
  /** How far past the edge the loosest flecks reach. */
  spread: number;
  /** Chip size at the edge, before it shrinks with distance. */
  size: number;
  near: string[];
  far: string[];
  seed: number;
};

export function chips(o: ChipOptions): Chip[] {
  const random = seeded(o.seed);
  const out: Chip[] = [];
  for (let i = 0; i < o.count; i++) {
    const angle = o.from + random() * (o.to - o.from);
    const drift = Math.pow(random(), 3) * o.spread;
    const fade = 1 - drift / (o.spread * 1.4);
    const paints = drift < o.spread * 0.4 ? o.near : o.far;
    const point = polar(o.cx, o.cy, o.edge - o.size * 1.2 + drift, angle);
    out.push({
      x: round(point.x),
      y: round(point.y),
      w: round((0.4 + random()) * o.size * fade + 1),
      h: round((0.3 + random() * 0.6) * o.size * fade + 1),
      turn: round(angle + 90 + (random() - 0.5) * 70),
      paint: paints[Math.floor(random() * paints.length)],
    });
  }
  return out;
}

/** Our five papers, innermost first, with the colour of each slat's side. */
export const PAPERS: Omit<Band, "radius" | "width">[] = [
  { paint: "url(#leaves)", side: "#7E2214" },
  { paint: "#E8823A", side: "#9C4E19" },
  { paint: "url(#ticks)", side: "#7A5A1C" },
  { paint: "#8FA58C", side: "#55684F" },
  { paint: "url(#waves)", side: "#183A55" },
];

/**
 * The forest ring from the reference: three moss greens outside, with thin
 * vermilion and gold bands from our palette on the inner edge.
 */
export const GREENS: Omit<Band, "radius">[] = [
  { paint: "url(#leaves)", side: "#7E2214", width: 8 },
  { paint: "url(#ticks)", side: "#7A5A1C", width: 8 },
  { paint: "url(#moss-deep)", side: "#0E2215", width: 22 },
  { paint: "url(#moss)", side: "#173521", width: 22 },
  { paint: "url(#moss-light)", side: "#2A4B2A", width: 20 },
];

export const MOSS_NEAR = ["url(#moss)", "url(#moss-light)", "#2B5232"];
export const MOSS_FAR = ["#3F6B3D", "#2B5232", "#6E8F52", "#1E3F26", "#C9A04A"];

/** Lays bands edge to edge outward from `inner`, scaled by `scale`. */
export function stack(inner: number, layers: Omit<Band, "radius">[], scale = 1): Band[] {
  let r = inner;
  return layers.map((layer) => {
    const width = layer.width * scale;
    const band = { ...layer, width, radius: r + width / 2 };
    r += width;
    return band;
  });
}

/**
 * The Orbit mark in a 120 unit box: a forest ring around a sphere left of
 * centre, crumbling to the right. Shared by the in-app logo and the icon.
 */
export const LOGO_CENTER = { x: 34, y: 64 };
const LOGO_INNER = 24;
const LOGO_SCALE = 0.42;

export function logoRing(): { slats: Slat[]; torn: Chip[] } {
  const bands = stack(LOGO_INNER, GREENS, LOGO_SCALE);
  const outer = bands[bands.length - 1].radius + bands[bands.length - 1].width / 2;
  const { x: cx, y: cy } = LOGO_CENTER;
  return {
    slats: relief({ cx, cy, bands, from: 0, to: 360, step: 6, minHeight: 0.8, maxHeight: 2.6, seed: 3 }),
    torn: chips({
      cx,
      cy,
      edge: outer,
      from: -80,
      to: 80,
      count: 150,
      spread: 34,
      size: 2.6,
      near: MOSS_NEAR,
      far: MOSS_FAR,
      seed: 8,
    }),
  };
}
