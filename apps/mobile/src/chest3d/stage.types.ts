import type { MutableRefObject } from 'react';

import type { Rarity } from '../features/quests';

/** Written by the screen, read every frame, so a 3D canvas does not render again with React. */
export interface ChestClock {
  /** Milliseconds since the server answered; null while it has not. */
  t: number | null;
  rarity: Rarity;
  /** The colour of the rarity. */
  color: string;
  /** "Reduce motion": the chest rests open at once and nothing drifts. */
  still: boolean;
}

export interface ChestStageProps {
  kind: string;
  clock: MutableRefObject<ChestClock>;
  /** A piece of clothing that dropped, drawn as its own 3D model; null for creatures and boost items. */
  item: string | null;
  /** A creature that dropped and has a 3D model (`hasCreatureModel`), drawn as that model; null otherwise. */
  creature?: string | null;
  /** A boost item that dropped and has a 3D model (`hasWorldModel`), drawn as that model; null otherwise. */
  boost?: string | null;
  /** What the burst throws, once the server answered. */
  burst: { seed: number; rarity: Rarity; color: string } | null;
  /** Told whether the flat stage is shown (no 3D), so the screen draws the reward itself. */
  onFlat?: (flat: boolean) => void;
}
