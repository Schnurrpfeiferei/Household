// The first village (#159): a small round island with a few buildings that lead to parts of the app, trees and a
// fence. Plain data, so a later map can come from the server as JSON in the same shape.
import type { Vec } from './motion';

export type Building = 'house' | 'farm_house';

export interface Place {
  /** What the building leads to. */
  key: 'kitchen' | 'money' | 'today' | 'library' | 'chest';
  model: Building;
  at: Vec;
  /** Which way the door faces, in radians (0: towards the camera). */
  turn: number;
}

export interface WorldMap {
  version: 1;
  radius: number;
  places: Place[];
  trees: Vec[];
  fences: { at: Vec; turn: number }[];
  /** Where the avatar starts. */
  start: Vec;
  /** Where an earned chest stands. */
  chest: Vec;
}

export const VILLAGE: WorldMap = {
  version: 1,
  radius: 9,
  places: [
    { key: 'kitchen', model: 'house', at: { x: -4, z: -3 }, turn: 0.3 },
    { key: 'money', model: 'farm_house', at: { x: 4, z: -3.5 }, turn: -0.3 },
    { key: 'library', model: 'house', at: { x: 0, z: -6.5 }, turn: 0 },
  ],
  trees: [
    { x: -6.5, z: 1 },
    { x: -5, z: 4.5 },
    { x: 6.5, z: 1.5 },
    { x: 5.5, z: 5 },
    { x: -1.5, z: -7.8 },
    { x: 2.2, z: -7.6 },
    { x: 7.5, z: -2 },
  ],
  fences: [
    { at: { x: -2, z: 2.5 }, turn: 0 },
    { at: { x: 2, z: 2.5 }, turn: 0 },
  ],
  start: { x: 0, z: 2 },
  chest: { x: 2.5, z: 0.5 },
};

/** The place whose door is within `reach` of `at`, the nearest first, or null. */
export function nearPlace(map: WorldMap, at: Vec, reach = 2.2, chest = false): Place | null {
  let best: Place | null = null;
  let distance = reach;
  if (chest && Math.hypot(map.chest.x - at.x, map.chest.z - at.z) <= 1.4) return { key: 'chest', model: 'house', at: map.chest, turn: 0 };
  for (const p of map.places) {
    const d = Math.hypot(p.at.x - at.x, p.at.z + 1.4 - at.z);
    if (d <= distance) {
      best = p;
      distance = d;
    }
  }
  return best;
}
