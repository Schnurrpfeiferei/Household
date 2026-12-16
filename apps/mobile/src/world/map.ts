// The first village (#159): a small round island with a few buildings, trees and a fence. The buildings no longer
// lead to parts of the app (#253): the world is for play. Plain data, so a later map can come from the server as JSON in the same shape.
import type { Vec } from './motion';

export type Building = 'house' | 'farm_house';

export interface BuildingSpot {
  model: Building;
  at: Vec;
  /** Which way the door faces, in radians (0: towards the camera). */
  turn: number;
}

/** Something in reach that the action button uses. */
export interface Place {
  key: 'chest';
  at: Vec;
}

export interface WorldMap {
  version: 1;
  radius: number;
  buildings: BuildingSpot[];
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
  buildings: [
    { model: 'house', at: { x: -4, z: -3 }, turn: 0.3 },
    { model: 'farm_house', at: { x: 4, z: -3.5 }, turn: -0.3 },
    { model: 'house', at: { x: 0, z: -6.5 }, turn: 0 },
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

/** The thing in reach of `at` that the action button would use, or null: for now only a waiting chest. */
export function nearPlace(map: WorldMap, at: Vec, chest = false): Place | null {
  if (chest && Math.hypot(map.chest.x - at.x, map.chest.z - at.z) <= 1.4) return { key: 'chest', at: map.chest };
  return null;
}
