import { describe, expect, it } from 'vitest';

import { MASCOT_VIEW, durationMs, mascotFrame, type MascotMove } from './mascot';

describe('the mascot', () => {
  it.each<MascotMove>(['hello', 'done'])('%s stays in view and comes to rest', (move) => {
    const [left, top, width, height] = MASCOT_VIEW;
    expect(durationMs(move)).toBeLessThan(5000);
    for (let at = 0; at <= durationMs(move); at += 40) {
      for (const shape of mascotFrame(move, at)) {
        for (const s of shape.path) {
          if (s.kind === 'close') continue;
          expect(s.x).toBeGreaterThanOrEqual(left);
          expect(s.x).toBeLessThanOrEqual(left + width);
          expect(s.y).toBeGreaterThanOrEqual(top);
          expect(s.y).toBeLessThanOrEqual(top + height);
        }
      }
    }
    const held = mascotFrame(move, durationMs(move));
    expect(held).not.toEqual(mascotFrame(move, durationMs(move) / 3));
    expect(held).toEqual(mascotFrame(move, durationMs(move) * 10));
  });
});
