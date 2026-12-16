// Daily quests, chests and creatures. The server decides all of it; this file
// holds what the app does with the answers: the types of the protocol, how a
// creature looks (made from its key, so a species the app has never heard of
// still gets a face), and the small store the screens read.

export type Rarity = 'common' | 'rare' | 'epic' | 'legendary';
export const RARITIES: Rarity[] = ['common', 'rare', 'epic', 'legendary'];

export interface Quest {
  id: number;
  key: string;
  kind: string;
  goal: number;
  progress: number;
  chest: string;
  chest_id: number | null;
}

export interface Chest {
  id: number;
  key: string;
  earned_at_ms: number;
  season: string | null;
  /** What it drops: `creature`, `clothing` or `boost`; a newer server may add more. */
  drops: string;
}

/** The elements the app has an icon for. A newer server may send others; those show a plain icon. */
export type Element = 'fire' | 'water' | 'plant';
export const ELEMENTS: Element[] = ['fire', 'water', 'plant'];
export const isElement = (value: string): value is Element => (ELEMENTS as string[]).includes(value);
/** The text of an element's name; an element the app does not know gets a general one. */
export const elementTextKey = (element: string) => (isElement(element) ? `element-${element}` : 'element-unknown');

export interface Stats {
  health: number;
  attack: number;
  defense: number;
  speed: number;
}
export const STAT_KEYS: (keyof Stats)[] = ['health', 'attack', 'defense', 'speed'];

export interface Creature {
  species: string;
  rarity: Rarity;
  /** The element of the species, or `unknown`. */
  element: string;
  count: number;
  season: string | null;
  first_at_ms: number | null;
  level: number;
  /** Experience towards the next level. */
  experience: number;
  /** What the next level asks for; null at the level cap. */
  next_level_experience: number | null;
  stats: Stats;
  /** The permanent gains of stat boosters; they are in `stats` already. */
  bonus: Stats;
  companion: boolean;
}

/** 0 to 1: how far a creature is to its next level; 1 when it is at the cap. */
export const experienceRatio = (c: Pick<Creature, 'experience' | 'next_level_experience'>) =>
  c.next_level_experience === null ? 1 : c.next_level_experience <= 0 ? 1 : Math.min(1, Math.max(0, c.experience / c.next_level_experience));
export const isMaxed = (c: Pick<Creature, 'next_level_experience'>) => c.next_level_experience === null;

/** Creatures of one element, or all of them when `element` is null. "unknown" shows the ones the app has no icon for. */
export const filterByElement = (list: Creature[], element: Element | 'unknown' | null): Creature[] =>
  element === null
    ? list
    : list.filter((c) => (element === 'unknown' ? !isElement(c.element) : c.element === element));

export interface OpenedChest {
  chest: number;
  chest_key: string;
  /** `creature`, `clothing` or `boost`. */
  kind: string;
  /** The creature species; empty for clothing and boost items. */
  species: string;
  rarity: Rarity;
  element: string;
  season: string | null;
  is_new: boolean;
  count: number;
  /** What a duplicate gave its species; 0 for a new one or at the level cap. */
  experience_gained: number;
  /** The level of the species after this chest. */
  level: number;
  leveled_up: boolean;
  /** Experience towards the next level now, and what it asks for (null at the cap). */
  experience: number;
  next_level_experience: number | null;
  /** The clothing or boost item that dropped, for those chests. */
  item: string | null;
  slot: string | null;
}

/** The colour that stands for a rarity: glow, banner and frame. */
export const RARITY_COLOR: Record<Rarity, string> = {
  common: '#8d949e',
  rare: '#3d8bfd',
  epic: '#b05cf2',
  legendary: '#f7b500',
};

export const CHEST_COLORS: Record<string, { body: string; trim: string }> = {
  wooden: { body: '#9a6b3f', trim: '#5e3d1e' },
  silver: { body: '#b9c2cc', trim: '#6f7a86' },
  golden: { body: '#f2c14e', trim: '#a8741a' },
  clothing: { body: '#2f9e8f', trim: '#17655b' },
  boost: { body: '#c0568a', trim: '#7a2c58' },
  royal: { body: '#5b3fa8', trim: '#f2c14e' },
};
const FALLBACK_CHEST = CHEST_COLORS.wooden;
export const chestColors = (key: string) => CHEST_COLORS[key] ?? FALLBACK_CHEST;

/** Quest kinds the app has words for; any other gets a general text. */
const KNOWN_KINDS = [
  'task_done',
  'shopping_added',
  'expense_logged',
  'recipe_saved',
  'meal_planned',
  'note_written',
  'bill_paid',
  'saving_deposited',
  'meal_cooked',
  'shopping_ticked',
  'routine_done',
  'any_activity',
  'dailies_cleared',
];
export const questTextKey = (kind: string) => (KNOWN_KINDS.includes(kind) ? `quest-${kind}` : 'quest-unknown');

export const KNOWN_SPECIES = [
  'mossling', 'puddlefin', 'crumbbug', 'dustbunny', 'sprouty', 'pebblet', 'drizzlet', 'wickling',
  'kettlefox', 'ladlepup', 'breadwing', 'thimbleowl', 'pantrycat', 'saltwhale',
  'hearthdrake', 'cinderkit', 'tidelantern', 'gildedstag',
  'ember_wyrm', 'aurora_stag', 'hearthkeeper',
];
export const creatureTextKey = (species: string) => (KNOWN_SPECIES.includes(species) ? `creature-${species}` : 'creature-unknown');
export const KNOWN_CHESTS = ['wooden', 'silver', 'golden', 'clothing', 'boost', 'royal'];
export const chestTextKey = (key: string) => (KNOWN_CHESTS.includes(key) ? `chest-${key}` : 'chest-unknown');

/** 0 to 1: how far a quest is. */
export const questRatio = (q: Pick<Quest, 'goal' | 'progress'>) => (q.goal <= 0 ? 1 : Math.min(1, Math.max(0, q.progress / q.goal)));
export const questDone = (q: Pick<Quest, 'goal' | 'progress'>) => q.progress >= q.goal;

/**
 * Days left in the week of the weekly quests, today included: 7 on a Monday, 1
 * on Sunday. Both days are `YYYY-MM-DD`; 0 when either is missing, as from an
 * older server.
 */
export function daysLeftInWeek(day: string, weekEnds: string): number {
  const at = Date.parse(`${day}T00:00:00Z`);
  const end = Date.parse(`${weekEnds}T00:00:00Z`);
  if (Number.isNaN(at) || Number.isNaN(end) || end < at) return 0;
  return Math.round((end - at) / 86_400_000) + 1;
}

/** Chests of the same kind together, in the order the kinds first appear. */
export function groupChests(chests: Chest[]): { key: string; ids: number[] }[] {
  const groups: { key: string; ids: number[] }[] = [];
  for (const c of chests) {
    const group = groups.find((g) => g.key === c.key);
    if (group) group.ids.push(c.id);
    else groups.push({ key: c.key, ids: [c.id] });
  }
  return groups;
}

/** The collection as a page shows it: rarer first, found before not found within a rarity. */
export function sortCreatures(list: Creature[]): Creature[] {
  const rank = (r: Rarity) => RARITIES.indexOf(r);
  return [...list].sort(
    (a, b) => rank(b.rarity) - rank(a.rarity) || Number(b.count > 0) - Number(a.count > 0) || a.species.localeCompare(b.species),
  );
}

// --- How a creature looks ---------------------------------------------------

export type Shape = 'round' | 'tall' | 'wide';
export type Ears = 'none' | 'cat' | 'round' | 'horns' | 'antenna';
export interface Look {
  shape: Shape;
  ears: Ears;
  wings: boolean;
  tail: boolean;
  spots: boolean;
  eyes: 'dot' | 'big' | 'sleepy';
  hue: number;
  accent: number;
  rarity: Rarity;
}

/** FNV-1a, so that a species looks the same on every device and every run. */
function hash(text: string): number {
  let h = 0x811c9dc5;
  for (let i = 0; i < text.length; i++) {
    h ^= text.charCodeAt(i);
    h = Math.imul(h, 0x01000193) >>> 0;
  }
  return h >>> 0;
}

function stream(seed: number): () => number {
  let a = seed >>> 0;
  return () => {
    a = (a + 0x6d2b79f5) >>> 0;
    let t = a;
    t = Math.imul(t ^ (t >>> 15), t | 1);
    t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}

const pick = <T,>(next: () => number, from: T[]): T => from[Math.floor(next() * from.length)];

export function creatureLook(species: string, rarity: Rarity): Look {
  const next = stream(hash(species));
  const hue = Math.floor(next() * 360);
  return {
    shape: pick(next, ['round', 'tall', 'wide'] as Shape[]),
    ears: pick(next, ['none', 'cat', 'round', 'horns', 'antenna'] as Ears[]),
    wings: next() < (rarity === 'common' ? 0.1 : 0.4),
    tail: next() < 0.6,
    spots: next() < 0.4,
    eyes: pick(next, ['dot', 'big', 'sleepy'] as const),
    hue,
    accent: (hue + 140 + Math.floor(next() * 80)) % 360,
    rarity,
  };
}

export const hsl = (h: number, s: number, l: number) => `hsl(${Math.round(h)}, ${s}%, ${l}%)`;

// --- The store --------------------------------------------------------------

type Http = <T>(method: string, path: string, body?: unknown) => Promise<T>;

/** Quests, chests and creatures as the server last said them. Online only: the server owns them. */
export class Rewards {
  day = '';
  quests: Quest[] = [];
  /** This week's quests (#251): harder, with a royal chest. Empty from an older server. */
  weekly: Quest[] = [];
  /** The Sunday the weekly quests end on; empty from an older server. */
  weekEnds = '';
  chests: Chest[] = [];
  creatures: Creature[] | null = null;
  /** The server answered at least once. */
  loaded = false;

  constructor(private readonly http: Http) {}

  /** Quests and chests; kept as they were when the server cannot be reached. */
  async load(): Promise<void> {
    try {
      const [quests, chests] = await Promise.all([
        this.http<{ day: string; quests: Quest[]; weekly?: Quest[]; week_ends?: string }>('GET', '/api/quests'),
        this.http<{ chests: Chest[] }>('GET', '/api/chests'),
      ]);
      this.day = quests.day;
      this.quests = quests.quests;
      this.weekly = quests.weekly ?? [];
      this.weekEnds = quests.week_ends ?? '';
      this.chests = chests.chests;
      this.loaded = true;
    } catch {
      // Offline, or an older server without quests: keep what is shown.
    }
  }

  async loadCreatures(): Promise<void> {
    try {
      this.creatures = (await this.http<{ creatures: Creature[] }>('GET', '/api/creatures')).creatures;
    } catch {
      // Keep the collection as it was.
    }
  }

  /** The creature that gets the experience of daily play, if there is one. */
  companion(): Creature | null {
    return this.creatures?.find((c) => c.companion) ?? null;
  }

  /** After something may have changed: quests and chests, and the collection when it is shown or a companion plays. */
  async refresh(): Promise<void> {
    await this.load();
    if (this.creatures === null || this.companion()) await this.loadCreatures();
  }

  /** Picks the companion, or none for null. The server checks that the person owns it. */
  async setCompanion(species: string | null): Promise<void> {
    const answer = await this.http<{ creatures: Creature[] }>('PUT', '/api/companion', { species });
    this.creatures = answer.creatures;
  }

  /**
   * Tells the server a recipe was cooked to the end of cook mode (#252), which
   * counts for cooking quests, then reads the quests again. A recipe the
   * server has not seen yet (id 0) is skipped, and so is a failure: cooking is
   * never held up by a quest.
   */
  async cooked(recipe: number): Promise<void> {
    if (!Number.isSafeInteger(recipe) || recipe <= 0) return;
    try {
      await this.http<unknown>('POST', `/api/recipes/${recipe}/cooked`);
    } catch {
      return;
    }
    await this.load();
  }

  /** Opens a chest on the server; the creature is whatever the server rolled. */
  async open(id: number): Promise<OpenedChest> {
    const opened = await this.http<OpenedChest>('POST', `/api/chests/${id}/open`);
    this.chests = this.chests.filter((c) => c.id !== id);
    await this.loadCreatures();
    return opened;
  }
}
