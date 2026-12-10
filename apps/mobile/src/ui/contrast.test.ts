import { describe, expect, it } from 'vitest';

import { colorOf, contrast, pairs } from './contrast';

describe('contrast', () => {
  it('is 21 for black on white and 1 for a colour on itself', () => {
    expect(contrast('#000000', '#ffffff')).toBeCloseTo(21, 5);
    expect(contrast('#5c574e', '#5c574e')).toBeCloseTo(1, 5);
  });

  for (const scheme of ['light', 'dark'] as const) {
    it(`meets WCAG AA for every promised pair in the ${scheme} theme`, () => {
      const failing = pairs()
        .map((p) => ({ ...p, ratio: contrast(colorOf(p.fg, scheme), colorOf(p.bg, scheme)) }))
        .filter((p) => p.ratio < p.min)
        .map((p) => `${p.fg} on ${p.bg}: ${p.ratio.toFixed(2)} < ${p.min}`);
      expect(failing).toEqual([]);
    });
  }
});
