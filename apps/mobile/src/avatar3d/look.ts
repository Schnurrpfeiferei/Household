// From what the server says (three colours, what is worn) to what the figure shows.

import { DEFAULT_LOOK, wornIn, type AvatarLook, type Worn } from '../features/avatar';
import type { Look } from './figure';

/**
 * Faces are never chosen: the app picks one for an animation or a situation, and
 * until it does, this friendly one is shown.
 */
export const DEFAULT_FACE = 'face_friendly';

/** An empty slot shows nothing (bare feet); an id the app does not know shows nothing either. */
export function lookOf(look: AvatarLook, worn: Worn[], face: string = DEFAULT_FACE): Look {
  const at = (slot: Parameters<typeof wornIn>[1]) => wornIn(worn, slot) ?? '';
  return { hair: at('hair'), face, top: at('top'), bottom: at('bottom'), shoes: at('shoes'), hairColor: look.hair_color, skin: look.skin, underwearColor: look.underwear_color ?? DEFAULT_LOOK.underwear_color };
}
