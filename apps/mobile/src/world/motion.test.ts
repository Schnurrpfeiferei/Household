import { describe, expect, it } from 'vitest';

import { ease, follow, fps, step, stick } from './motion';

describe('moving in the world', () => {
  it('reads the stick with a dead zone and a full ring', () => {
    expect(stick(2, 0, 50)).toEqual({ x: 0, z: 0 });
    const full = stick(100, 0, 50);
    expect(full.x).toBeCloseTo(1);
    const half = stick(0, 25, 50);
    expect(half.z).toBeCloseTo(0.5);
  });

  it('walks, turns and stays on the island', () => {
    const still = step({ x: 0, z: 0 }, 1, { x: 0, z: 0 }, 0.1, 2, 5);
    expect(still.moving).toBe(false);
    expect(still.heading).toBe(1);
    const walked = step({ x: 0, z: 0 }, 0, { x: 1, z: 0 }, 0.5, 2, 5);
    expect(walked.at.x).toBeCloseTo(1);
    expect(walked.heading).toBeCloseTo(Math.PI / 2);
    const edge = step({ x: 4.9, z: 0 }, 0, { x: 1, z: 0 }, 1, 2, 5);
    expect(Math.hypot(edge.at.x, edge.at.z)).toBeCloseTo(5);
  });

  it('eases and follows', () => {
    expect(ease(0, 10, 5, 10)).toBeCloseTo(10);
    expect(follow({ x: 0.5, z: 0 }, { x: 0, z: 0 }, 1)).toEqual({ x: 0.5, z: 0 });
    expect(follow({ x: 4, z: 0 }, { x: 0, z: 0 }, 1)).toEqual({ x: 1, z: 0 });
  });

  it('counts frames per second', () => {
    expect(fps([1 / 60, 1 / 60, 1 / 60])).toBe(60);
    expect(fps([])).toBe(0);
  });
});

import { VILLAGE, nearPlace } from './map';

describe('the village', () => {
  it('finds the door in reach', () => {
    const kitchen = VILLAGE.places.find((p) => p.key === 'kitchen')!;
    expect(nearPlace(VILLAGE, { x: kitchen.at.x, z: kitchen.at.z + 1.4 })?.key).toBe('kitchen');
    expect(nearPlace(VILLAGE, VILLAGE.start)).toBeNull();
  });

  it('keeps everything on the island', () => {
    for (const p of [...VILLAGE.places.map((x) => x.at), ...VILLAGE.trees, VILLAGE.start]) expect(Math.hypot(p.x, p.z)).toBeLessThan(VILLAGE.radius);
  });
});

import { skyAt, towards } from './motion';

describe('day, night and tapping', () => {
  it('has day, dusk and night', () => {
    expect(skyAt(12).night).toBe(false);
    expect(skyAt(19).sky).toBe(skyAt(6).sky);
    expect(skyAt(23).night).toBe(true);
  });

  it('walks to a tapped point and stops there', () => {
    expect(towards({ x: 0, z: 0 }, { x: 3, z: 4 })).toEqual({ x: 0.6, z: 0.8 });
    expect(towards({ x: 0, z: 0 }, { x: 0.1, z: 0 })).toEqual({ x: 0, z: 0 });
    expect(towards({ x: 0, z: 0 }, null)).toEqual({ x: 0, z: 0 });
  });
});

describe('a chest in the village', () => {
  it('is in reach only when there is one', () => {
    expect(nearPlace(VILLAGE, VILLAGE.chest, 2.2, true)?.key).toBe('chest');
    expect(nearPlace(VILLAGE, VILLAGE.chest, 2.2, false)).toBeNull();
  });
});
