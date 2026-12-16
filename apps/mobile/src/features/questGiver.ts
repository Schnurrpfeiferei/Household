// The village character who hands out the day's quests (#230). The first time a
// person opens the quests on a server day, one of these presets greets them with
// a short story. The presets are made of the avatar's own items, faces and
// colours, so no new art is needed. The server day picks the character and the
// story, so every device of the person tells the same one that day.

import type { AvatarLook, Worn } from './avatar';

export interface QuestGiver {
  /** Names the texts: `quest-giver-<id>-name` and `quest-giver-<id>-story-<n>`. */
  id: string;
  look: AvatarLook;
  worn: Worn[];
  /** The face while the story is told; a laughing one follows when it is done. */
  face: string;
  /** How many stories the catalogs hold for this character. */
  stories: number;
}

const wear = (hair: string, top: string, bottom: string, shoes: string): Worn[] => [
  { slot: 'hair', item: hair },
  { slot: 'top', item: top },
  { slot: 'bottom', item: bottom },
  { slot: 'shoes', item: shoes },
];

export const QUEST_GIVERS: QuestGiver[] = [
  {
    id: 'hazel',
    look: { skin: '#F4C7A4', hair_color: '#A9A6A3', underwear_color: '#F2F2EE' },
    worn: wear('hair_buns', 'top_open_hoodie_orange', 'bottom_skirt_red', 'shoes_sneakers_red'),
    face: 'face_friendly',
    stories: 3,
  },
  {
    id: 'pip',
    look: { skin: '#C68E5E', hair_color: '#C8682E', underwear_color: '#2E2F34' },
    worn: wear('hair_spiky', 'top_varsity_jacket_blue', 'bottom_cargo_olive', 'shoes_sneakers_black'),
    face: 'face_determined',
    stories: 3,
  },
  {
    id: 'mira',
    look: { skin: '#9C6340', hair_color: '#E3BC6E', underwear_color: '#8FD3BC' },
    worn: wear('hair_braids', 'top_plain_tshirt_green', 'bottom_overalls_light', 'shoes_sneakers'),
    face: 'face_cheeky',
    stories: 3,
  },
  {
    id: 'bo',
    look: { skin: '#6B4230', hair_color: '#4F74B8', underwear_color: '#3C5584' },
    worn: wear('hair_short', 'top_hoodie_stripes', 'bottom_jeans_black', 'shoes_sneakers_navy'),
    face: 'face_curious',
    stories: 3,
  },
];

/** The face shown once the story is told. */
export const HAPPY_FACE = 'face_laughing';

/** FNV-1a, so that a day picks the same character on every device. */
function hash(text: string): number {
  let h = 0x811c9dc5;
  for (let i = 0; i < text.length; i++) {
    h ^= text.charCodeAt(i);
    h = Math.imul(h, 0x01000193) >>> 0;
  }
  return h >>> 0;
}

/**
 * The character and story of a server day (`YYYY-MM-DD`). Two days in a row never
 * have the same character, so the village feels alive.
 */
export function questGiverOf(day: string): { giver: QuestGiver; story: number; storyKey: string; nameKey: string } {
  const n = QUEST_GIVERS.length;
  const dayNumber = Math.floor(Date.parse(`${day}T00:00:00Z`) / 86_400_000);
  // A day the app cannot read still gets someone.
  const index = Number.isFinite(dayNumber) ? ((dayNumber % n) + n) % n : hash(day) % n;
  const giver = QUEST_GIVERS[index];
  const story = (hash(`${day}:${giver.id}`) % giver.stories) + 1;
  return { giver, story, storyKey: `quest-giver-${giver.id}-story-${story}`, nameKey: `quest-giver-${giver.id}-name` };
}

/** Where the device keeps the day of the last greeting. */
export interface Memory {
  getItem(key: string): Promise<string | null>;
  setItem(key: string, value: string): Promise<void>;
}

export const GREETED_KEY = 'quest-giver-greeted-day';

/** Whether to greet: there is a day with quests, and it is not the day of the last greeting. */
export const shouldGreet = (day: string, questCount: number, lastGreeted: string | null): boolean =>
  day !== '' && questCount > 0 && day !== lastGreeted;

export const lastGreeted = (memory: Memory): Promise<string | null> => memory.getItem(GREETED_KEY).catch(() => null);
export const rememberGreeted = (day: string, memory: Memory): Promise<void> => memory.setItem(GREETED_KEY, day).catch(() => undefined);

/** How much of the story shows after `ms`, typed at `perChar` milliseconds a character. */
export const typedLength = (text: string, ms: number, perChar = 28): number => Math.min(text.length, Math.max(0, Math.floor(ms / perChar)));
