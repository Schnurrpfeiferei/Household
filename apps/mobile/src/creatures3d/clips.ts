// The animation clips of a rigged creature model (#306), named the same for every species and made to
// play in place, plus which way the model faces. Shared by the app and the sprite renderer.

import type { AnimationClip, KeyframeTrack } from 'three';

/** The clips a creature may have. Bipeds have all three; four-legged, six-legged, swimming and snake-like creatures only move. */
export type CreatureMove = 'idle' | 'walk' | 'jump';

/**
 * Which way to turn a model so it faces +z, as the chests and the avatar do: Tripo's models, still or
 * rigged, face +x.
 */
export const CREATURE_FACING = -Math.PI / 2;

/** Tripo names preset clips like `preset:quadruped:walk` or `preset:aquatic:march`. */
function moveOf(name: string): CreatureMove | null {
  const last = name.split(':').pop()?.toLowerCase() ?? '';
  if (last === 'idle') return 'idle';
  if (last === 'walk' || last === 'march') return 'walk';
  if (last === 'jump') return 'jump';
  return null;
}

/**
 * Takes the drift out of a position track: the motion that carries the whole body forward over the clip
 * goes, the bob and sway stay, so the clip loops on the spot and the game moves the creature itself.
 */
function inPlace(track: KeyframeTrack): void {
  // A cloned track may share its arrays with the original.
  track.values = track.values.slice();
  const { times, values } = track;
  const n = times.length;
  if (n < 2 || values.length !== n * 3) return;
  const span = times[n - 1] - times[0] || 1;
  for (let axis = 0; axis < 3; axis++) {
    const drift = values[(n - 1) * 3 + axis] - values[axis];
    for (let i = 0; i < n; i++) values[i * 3 + axis] -= (drift * (times[i] - times[0])) / span;
  }
}

/** The model's clips by move, each a copy that plays on the spot. */
export function creatureClips(clips: readonly AnimationClip[]): Partial<Record<CreatureMove, AnimationClip>> {
  const out: Partial<Record<CreatureMove, AnimationClip>> = {};
  for (const clip of clips) {
    const move = moveOf(clip.name);
    if (!move || out[move]) continue;
    const copy = clip.clone();
    copy.name = move;
    for (const track of copy.tracks) if (track.name.endsWith('.position')) inPlace(track);
    out[move] = copy;
  }
  return out;
}
