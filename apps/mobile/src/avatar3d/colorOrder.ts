// The order of colours in every picker: light to dark, worked out from the
// colour itself, never from the order of a manifest.

/** Red, green and blue from 0 to 255 of `#RGB` or `#RRGGBB`; black for anything else. */
export function rgbOf(hex: string): [number, number, number] {
  const match = /^#?([0-9a-f]{3}|[0-9a-f]{6})$/i.exec(hex.trim());
  if (!match) return [0, 0, 0];
  const digits = match[1].length === 3 ? [...match[1]].map((c) => c + c).join('') : match[1];
  const n = parseInt(digits, 16);
  return [(n >> 16) & 255, (n >> 8) & 255, n & 255];
}

/** The perceived lightness from 0 (black) to 1 (white): the relative luminance of sRGB. */
export function lightness(hex: string): number {
  const [r, g, b] = rgbOf(hex).map((v) => {
    const c = v / 255;
    return c <= 0.04045 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4;
  });
  return 0.2126 * r + 0.7152 * g + 0.0722 * b;
}

/** The hue in degrees from 0 to 360; greys have 0. */
export function hue(hex: string): number {
  const [r, g, b] = rgbOf(hex).map((v) => v / 255);
  const max = Math.max(r, g, b);
  const min = Math.min(r, g, b);
  if (max === min) return 0;
  const d = max - min;
  const h = max === r ? ((g - b) / d) % 6 : max === g ? (b - r) / d + 2 : (r - g) / d + 4;
  return (h * 60 + 360) % 360;
}

/**
 * `entries` from light to dark by the colour `colorOf` gives each. Colours that
 * look equally light (to a thousandth) are told apart by hue, then by `idOf`,
 * so the order is the same on every device whatever order they came in.
 */
export function sortLightToDark<T>(entries: readonly T[], colorOf: (entry: T) => string, idOf: (entry: T) => string): T[] {
  const round = (hex: string) => Math.round(lightness(hex) * 1000);
  return [...entries].sort(
    (a, b) =>
      round(colorOf(b)) - round(colorOf(a)) ||
      hue(colorOf(a)) - hue(colorOf(b)) ||
      idOf(a).localeCompare(idOf(b)),
  );
}
