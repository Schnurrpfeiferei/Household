import { describe, expect, it } from 'vitest';

import { dragCloses } from './drag';

describe('dragCloses', () => {
  it('closes past a third of the sheet', () => {
    expect(dragCloses(201, 0, 600)).toBe(true);
    expect(dragCloses(199, 0, 600)).toBe(false);
  });
  it('needs at least 80 pixels on a short sheet', () => {
    expect(dragCloses(60, 0, 150)).toBe(false);
    expect(dragCloses(81, 0, 150)).toBe(true);
  });
  it('closes on a flick down', () => {
    expect(dragCloses(30, 1.2, 600)).toBe(true);
  });
  it('never closes on an upward drag or a tap', () => {
    expect(dragCloses(-200, 2, 600)).toBe(false);
    expect(dragCloses(0, 0, 600)).toBe(false);
    expect(dragCloses(8, 2, 600)).toBe(false);
  });
});
