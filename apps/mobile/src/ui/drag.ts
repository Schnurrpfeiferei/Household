// Pure rules for dragging a sheet, kept apart from React Native so they can be unit tested.

/**
 * Whether a sheet dragged down by `dy` pixels, let go at `vy` pixels per millisecond, should
 * close: when pulled past a third of its height (at least 80) or flicked down (#243).
 */
export function dragCloses(dy: number, vy: number, height: number): boolean {
  if (dy <= 0) return false;
  return dy > Math.max(80, height / 3) || (vy > 0.8 && dy > 16);
}
