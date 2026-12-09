// The avatar: the 3D figure that stands for the person. The server owns the
// free colours, which items the person has unlocked and what they wear (the
// protocol types below, as the server sends them); the drawing is in
// `../avatar3d`. A key the app does not know (a newer server) is shown with a
// general text and no picture.

import type { Creature, Rarity } from './quests';

export type Slot = 'hair' | 'top' | 'bottom' | 'shoes';
export const SLOTS: Slot[] = ['hair', 'top', 'bottom', 'shoes'];
/** The slots that may be empty: bare feet. */
export const OPTIONAL_SLOTS: Slot[] = ['shoes'];

/** The three free colours, hex values from the manifest. Never locked. */
export interface AvatarLook {
  skin: string;
  hair_color: string;
  underwear_color: string;
}

export interface LookOptions {
  skin: string[];
  hair_color: string[];
  /** Missing from a server that does not know the underwear yet. */
  underwear_color?: string[];
}

export interface Worn {
  slot: Slot;
  item: string;
}

/** One item of the wardrobe. A colour of a piece is an item of its own. */
export interface WardrobeItem {
  key: string;
  slot: Slot;
  rarity: Rarity;
  season: string | null;
  default_unlocked: boolean;
  owned: boolean;
  first_at_ms: number | null;
}

export interface AvatarState {
  look: AvatarLook;
  options: LookOptions;
  worn: Worn[];
  items: WardrobeItem[];
}

/** What a person looks like before the server answers: the first colours of the manifest. */
export const DEFAULT_LOOK: AvatarLook = { skin: '#F4C7A4', hair_color: '#7A4E32', underwear_color: '#F2F2EE' };

/** What a new person wears, as on the server; shown until the server answers. */
export const STARTER_WORN: Worn[] = [
  { slot: 'hair', item: 'hair_short' },
  { slot: 'top', item: 'top_plain_tshirt' },
  { slot: 'bottom', item: 'bottom_jeans' },
  { slot: 'shoes', item: 'shoes_sneakers' },
];

/** What is worn in a slot, if anything. */
export const wornIn = (worn: Worn[], slot: Slot): string | null => worn.find((w) => w.slot === slot)?.item ?? null;

/** The items of a slot. */
export const itemsOf = (state: AvatarState | null, slot: Slot): WardrobeItem[] => (state?.items ?? []).filter((i) => i.slot === slot);

/** Whether the person can wear an item: unlocked, or free to everybody. An unknown key is not owned. */
export const isOwned = (state: AvatarState | null, key: string): boolean => !!state?.items.some((i) => i.key === key && i.owned);

/** The friends shown beside the avatar: the companion first, then the creatures found most recently. */
export function avatarFriends(creatures: Creature[] | null, max = 3): Creature[] {
  const found = (creatures ?? []).filter((c) => c.count > 0);
  const companion = found.filter((c) => c.companion);
  const recent = found.filter((c) => !c.companion).sort((a, b) => (b.first_at_ms ?? 0) - (a.first_at_ms ?? 0));
  return [...companion, ...recent].slice(0, max);
}

// --- The store ----------------------------------------------------------------

type Http = <T>(method: string, path: string, body?: unknown) => Promise<T>;

/** The avatar as the server last said it. Online only: the server owns it. */
export class AvatarStore {
  data: AvatarState | null = null;

  constructor(private readonly http: Http) {}

  /** The server's avatar; what was shown stays when it cannot be reached. */
  async load(): Promise<void> {
    try {
      this.data = await this.http<AvatarState>('GET', '/api/avatar');
    } catch {
      // Offline, or an older server without avatars: keep what is shown.
    }
  }

  async setLook(look: AvatarLook): Promise<void> {
    this.data = await this.http<AvatarState>('PUT', '/api/avatar/look', look);
  }

  /** Puts `item` on in `slot`, or empties the slot for null (shoes only). */
  async wear(slot: Slot, item: string | null): Promise<void> {
    this.data = await this.http<AvatarState>('PUT', '/api/avatar/worn', { slot, item });
  }
}
