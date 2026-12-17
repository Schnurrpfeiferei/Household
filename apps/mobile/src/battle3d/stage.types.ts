import type { BattleEvent } from '../features/battle';

/** One creature in the arena, as the screen shows it at this step of the playback. */
export interface ArenaFighter {
  species: string;
  element: string;
  boss: boolean;
  /** Fainted: lies down and fades until the next one is sent in. */
  down: boolean;
}

export interface BattleStageProps {
  /** The dungeon's key, for its arena; an unknown key gets a plain one. */
  dungeon: string;
  you: ArenaFighter;
  foe: ArenaFighter;
  /** The event being played and its place in the turn; each new one plays its animation once. */
  event: { at: number; event: BattleEvent } | null;
  /** "Reduce motion": no lunges, projectiles or particles, only the result. */
  still: boolean;
  /** Told whether the flat arena is shown (no 3D), so the screen draws the creatures itself. */
  onFlat: (flat: boolean) => void;
}
