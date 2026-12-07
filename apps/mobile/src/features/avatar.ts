// The avatar: a human figure that stands for the person. The server owns what
// can be chosen, what the person owns and what they wear (the protocol types
// below); this file holds the drawing, as plain data anchored to the body, and
// the small store the screens read.
//
// Everything is drawn in a 100 by 120 view. The head, the face and the torso
// have fixed anchors, so that every piece of equipment fits every base look.
// A key the app does not know (a newer server) is not drawn: the editor shows
// a generic tile for it.

import type { Creature, Rarity } from './quests';

export type Slot = 'head' | 'face' | 'outfit';
export const SLOTS: Slot[] = ['head', 'face', 'outfit'];

export interface AvatarLook {
  skin: string;
  hair_style: string;
  hair_color: string;
  face: string;
}
export type LookPart = keyof AvatarLook;
export const LOOK_PARTS: LookPart[] = ['skin', 'hair_style', 'hair_color', 'face'];

export type LookOptions = Record<LookPart, string[]>;

export interface Worn {
  slot: Slot;
  item: string;
}

export interface EquipmentItem {
  key: string;
  slot: Slot;
  rarity: Rarity;
  season: string | null;
  count: number;
  first_at_ms: number | null;
}

export interface AvatarState {
  look: AvatarLook;
  options: LookOptions;
  worn: Worn[];
  equipment: EquipmentItem[];
}

/** What a person looks like before choosing: the first option of each part, as on the server. */
export const DEFAULT_LOOK: AvatarLook = { skin: 'light', hair_style: 'short', hair_color: 'black', face: 'smile' };

/** The text of a slot or an option; a key the app has no words for gets a general one. */
export const slotTextKey = (slot: string) => ((SLOTS as string[]).includes(slot) ? `avatar-slot-${slot}` : 'avatar-slot-unknown');

// --- The drawing --------------------------------------------------------------

/** The view every drawing fits in. */
export const AVATAR_VIEW = { width: 100, height: 120 } as const;

/** Where things sit on the body. Equipment is placed from these, never from the look. */
export const ANCHORS = {
  head: { x: 50, y: 40, rx: 19, ry: 21 },
  eyeY: 40,
  eyes: [42, 58] as const,
  mouthY: 51,
  neck: { x: 50, y: 62 },
  torsoTop: 72,
} as const;

export interface PathPart {
  kind: 'path';
  d: string;
  fill?: string;
  stroke?: string;
  width?: number;
}
export interface CirclePart {
  kind: 'circle';
  cx: number;
  cy: number;
  r: number;
  fill?: string;
  stroke?: string;
  width?: number;
}
export type Part = PathPart | CirclePart;

const path = (d: string, fill?: string, stroke?: string, width = 0): PathPart => ({ kind: 'path', d, fill, stroke, width });
const circle = (cx: number, cy: number, r: number, fill?: string, stroke?: string, width = 0): CirclePart => ({ kind: 'circle', cx, cy, r, fill, stroke, width });

const INK = '#1d1b18';

export const SKIN_COLORS: Record<string, string> = { light: '#f6d5b8', fair: '#e9bd96', tan: '#cf9a6b', brown: '#9a6a45', deep: '#5f3d28' };
export const HAIR_COLORS: Record<string, string> = { black: '#1f1b1a', brown: '#6b4328', blonde: '#d9b45a', red: '#b4472a', gray: '#b8b8bf' };
const FALLBACK_SKIN = SKIN_COLORS.light;
const FALLBACK_HAIR = HAIR_COLORS.black;

/** Hair behind the head and hair in front of it, for a style; an unknown style is bald. */
function hair(style: string, color: string): { back: Part[]; front: Part[] } {
  const fringe = path('M31 38 C30 20 40 14 50 14 C60 14 70 20 69 38 C64 30 56 26 50 26 C44 26 36 30 31 38 Z', color);
  switch (style) {
    case 'short':
      return { back: [], front: [fringe] };
    case 'long':
      return { back: [path('M29 40 C27 18 40 12 50 12 C60 12 73 18 71 40 L74 78 L26 78 Z', color)], front: [fringe] };
    case 'curly':
      return {
        back: [circle(32, 32, 9, color), circle(40, 21, 9, color), circle(50, 17, 9, color), circle(60, 21, 9, color), circle(68, 32, 9, color), circle(31, 45, 7, color), circle(69, 45, 7, color)],
        front: [fringe],
      };
    case 'bun':
      return { back: [circle(50, 11, 8, color)], front: [fringe] };
    default:
      return { back: [], front: [] };
  }
}

function faceParts(face: string): Part[] {
  const [left, right] = ANCHORS.eyes;
  const eyes = [circle(left, ANCHORS.eyeY, 2.2, INK), circle(right, ANCHORS.eyeY, 2.2, INK)];
  switch (face) {
    case 'grin':
      return [...eyes, path('M42 49 Q50 61 58 49 Z', INK)];
    case 'calm':
      return [...eyes, path('M45 53 L55 53', undefined, INK, 2)];
    default:
      return [...eyes, path('M43 50 Q50 58 57 50', undefined, INK, 2)];
  }
}

function star(cx: number, cy: number, r: number): string {
  const points: string[] = [];
  for (let i = 0; i < 10; i++) {
    const radius = i % 2 === 0 ? r : r * 0.45;
    const angle = (Math.PI / 5) * i - Math.PI / 2;
    points.push(`${(cx + Math.cos(angle) * radius).toFixed(2)} ${(cy + Math.sin(angle) * radius).toFixed(2)}`);
  }
  return `M${points.join(' L')} Z`;
}

export interface Equipment {
  slot: Slot;
  /** Behind the body (a cape) or in front of it. */
  layer: 'back' | 'front';
  parts: Part[];
}

const [LEFT_EYE, RIGHT_EYE] = ANCHORS.eyes;

/** The art of every piece of equipment the app can draw, by key. */
export const EQUIPMENT_ART: Record<string, Equipment> = {
  cap: {
    slot: 'head',
    layer: 'front',
    parts: [path('M30 33 C30 14 70 14 70 33 Z', '#d6453d', '#a9322b', 1.5), path('M58 33 L82 36 C82 40 60 40 58 37 Z', '#a9322b')],
  },
  chef_hat: {
    slot: 'head',
    layer: 'front',
    parts: [
      path('M32 28 C21 28 21 12 34 13 C37 4 49 3 50 10 C52 3 64 4 66 13 C79 12 79 28 68 28 Z', '#fbfaf6', '#c9c7bd', 1.5),
      path('M32 28 L68 28 L68 35 L32 35 Z', '#fbfaf6', '#c9c7bd', 1.5),
    ],
  },
  crown: {
    slot: 'head',
    layer: 'front',
    parts: [
      path('M30 31 L32 11 L42 21 L50 7 L58 21 L68 11 L70 31 Z', '#f2c14e', '#a8741a', 1.5),
      circle(50, 24, 2.4, '#d6453d'),
      circle(38, 26, 1.8, '#3d8bfd'),
      circle(62, 26, 1.8, '#3d8bfd'),
    ],
  },
  round_glasses: {
    slot: 'face',
    layer: 'front',
    parts: [circle(LEFT_EYE, ANCHORS.eyeY, 6.5, 'rgba(255,255,255,0.25)', '#3b3b3b', 1.6), circle(RIGHT_EYE, ANCHORS.eyeY, 6.5, 'rgba(255,255,255,0.25)', '#3b3b3b', 1.6), path('M48.5 40 L51.5 40', undefined, '#3b3b3b', 1.6)],
  },
  sunglasses: {
    slot: 'face',
    layer: 'front',
    parts: [
      path('M34 36 L49 36 L49 43 Q49 47 45 47 L38 47 Q34 47 34 43 Z', INK),
      path('M51 36 L66 36 L66 43 Q66 47 62 47 L55 47 Q51 47 51 43 Z', INK),
      path('M49 38 L51 38', undefined, INK, 1.6),
    ],
  },
  star_shades: {
    slot: 'face',
    layer: 'front',
    parts: [path(star(LEFT_EYE, ANCHORS.eyeY, 8.5), '#f7b500', '#a8741a', 1.2), path(star(RIGHT_EYE, ANCHORS.eyeY, 8.5), '#f7b500', '#a8741a', 1.2), path('M48 39 L52 39', undefined, '#a8741a', 1.6)],
  },
  tshirt: {
    slot: 'outfit',
    layer: 'front',
    parts: [path('M24 120 C24 88 31 75 43 73 Q50 80 57 73 C69 75 76 88 76 120 Z', '#3d8bfd', '#2a63b8', 1.5)],
  },
  apron: {
    slot: 'outfit',
    layer: 'front',
    parts: [
      path('M24 120 C24 88 31 75 43 73 Q50 80 57 73 C69 75 76 88 76 120 Z', '#8d949e'),
      path('M38 79 L62 79 L68 120 L32 120 Z', '#f2e9d8', '#b8a98a', 1.5),
      path('M41 74 L38 79 M59 74 L62 79', undefined, '#b8a98a', 1.5),
      path('M43 92 L57 92 L57 102 L43 102 Z', undefined, '#b8a98a', 1.2),
    ],
  },
  cape: {
    slot: 'outfit',
    layer: 'back',
    parts: [path('M17 120 C13 90 28 70 50 70 C72 70 87 90 83 120 Z', '#b05cf2', '#7a2fc0', 1.5), circle(ANCHORS.neck.x, 73, 3, '#f2c14e', '#a8741a', 1)],
  },
};

export const hasArt = (key: string) => key in EQUIPMENT_ART;

/** The equipment of a slot that is worn and that the app can draw. */
function drawable(worn: Worn[], slot: Slot): Equipment | undefined {
  const item = worn.find((w) => w.slot === slot);
  const art = item ? EQUIPMENT_ART[item.item] : undefined;
  return art && art.slot === slot ? art : undefined;
}

/**
 * The parts of an avatar in drawing order, back to front: a cape, hair behind
 * the head, the torso, the outfit, the neck, the head, the face, hair in
 * front, glasses and the hat. Equipment is positioned from the anchors only.
 */
export function avatarParts(look: AvatarLook, worn: Worn[]): Part[] {
  const skin = SKIN_COLORS[look.skin] ?? FALLBACK_SKIN;
  const color = HAIR_COLORS[look.hair_color] ?? FALLBACK_HAIR;
  const { head, neck, torsoTop } = ANCHORS;
  const style = hair(look.hair_style, color);
  const outfit = drawable(worn, 'outfit');
  const parts: Part[] = [];
  if (outfit?.layer === 'back') parts.push(...outfit.parts);
  parts.push(...style.back);
  parts.push(path(`M24 120 C24 86 32 ${torsoTop} 50 ${torsoTop} C68 ${torsoTop} 76 86 76 120 Z`, '#8d949e'));
  if (outfit?.layer === 'front') parts.push(...outfit.parts);
  parts.push(path(`M43 ${neck.y - 6} L57 ${neck.y - 6} L57 ${neck.y + 10} Q50 ${neck.y + 14} 43 ${neck.y + 10} Z`, skin));
  parts.push({ kind: 'path', d: ellipse(head.x, head.y, head.rx, head.ry), fill: skin });
  parts.push(...faceParts(look.face));
  parts.push(...style.front);
  for (const slot of ['face', 'head'] as const) {
    const art = drawable(worn, slot);
    if (art) parts.push(...art.parts);
  }
  return parts;
}

/** An ellipse as a path of four curves, so that every part is a path or a circle. */
function ellipse(cx: number, cy: number, rx: number, ry: number): string {
  const k = 0.5522848;
  return (
    `M${cx + rx} ${cy} C${cx + rx} ${cy + ry * k} ${cx + rx * k} ${cy + ry} ${cx} ${cy + ry} ` +
    `C${cx - rx * k} ${cy + ry} ${cx - rx} ${cy + ry * k} ${cx - rx} ${cy} ` +
    `C${cx - rx} ${cy - ry * k} ${cx - rx * k} ${cy - ry} ${cx} ${cy - ry} ` +
    `C${cx + rx * k} ${cy - ry} ${cx + rx} ${cy - ry * k} ${cx + rx} ${cy} Z`
  );
}

export interface Box {
  left: number;
  top: number;
  right: number;
  bottom: number;
}

/**
 * The box around a part, with half its line width unless `withLine` is false:
 * paths use absolute M, L, C, Q and Z only, so every pair of numbers is a
 * point. (A line along the bottom edge of the view is clipped by it, which is
 * how the clothes meet the edge, so those are measured without their line.)
 */
export function partBox(part: Part, withLine = true): Box {
  const half = withLine ? (part.width ?? 0) / 2 : 0;
  if (part.kind === 'circle') {
    const reach = part.r + half;
    return { left: part.cx - reach, top: part.cy - reach, right: part.cx + reach, bottom: part.cy + reach };
  }
  const numbers = (part.d.match(/-?\d+(?:\.\d+)?/g) ?? []).map(Number);
  const xs: number[] = [];
  const ys: number[] = [];
  numbers.forEach((n, i) => (i % 2 === 0 ? xs : ys).push(n));
  return { left: Math.min(...xs) - half, top: Math.min(...ys) - half, right: Math.max(...xs) + half, bottom: Math.max(...ys) + half };
}

export const insideView = (box: Box) => box.left >= 0 && box.top >= 0 && box.right <= AVATAR_VIEW.width && box.bottom <= AVATAR_VIEW.height;

/** The friends shown beside the avatar: the companion first, then the creatures found most recently. */
export function avatarFriends(creatures: Creature[] | null, max = 3): Creature[] {
  const found = (creatures ?? []).filter((c) => c.count > 0);
  const companion = found.filter((c) => c.companion);
  const recent = found.filter((c) => !c.companion).sort((a, b) => (b.first_at_ms ?? 0) - (a.first_at_ms ?? 0));
  return [...companion, ...recent].slice(0, max);
}

/** Equipment of a slot, found items first and then by rarity, rarer first. */
export function sortEquipment(list: EquipmentItem[], slot: Slot): EquipmentItem[] {
  const rank = (r: Rarity) => ['common', 'rare', 'epic', 'legendary'].indexOf(r);
  return list
    .filter((e) => e.slot === slot)
    .sort((a, b) => Number(b.count > 0) - Number(a.count > 0) || rank(b.rarity) - rank(a.rarity) || a.key.localeCompare(b.key));
}

/** What is worn in a slot, if anything. */
export const wornIn = (worn: Worn[], slot: Slot): string | null => worn.find((w) => w.slot === slot)?.item ?? null;

/** The text of an equipment item; a key the app has no words for gets a general one. */
export const equipmentTextKey = (key: string) => (hasArt(key) ? `equipment-${key}` : 'equipment-unknown');
/** The text of an option of the base look; a key the app has no words for gets a general one. */
export const lookTextKey = (part: LookPart, key: string) => (KNOWN_OPTIONS[part].includes(key) ? `avatar-${part}-${key}` : `avatar-${part}-unknown`);
export const KNOWN_OPTIONS: Record<LookPart, string[]> = {
  skin: Object.keys(SKIN_COLORS),
  hair_style: ['short', 'long', 'curly', 'bun', 'bald'],
  hair_color: Object.keys(HAIR_COLORS),
  face: ['smile', 'grin', 'calm'],
};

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

  /** Puts `item` on in `slot`, or empties the slot for null. */
  async wear(slot: Slot, item: string | null): Promise<void> {
    this.data = await this.http<AvatarState>('PUT', '/api/avatar/worn', { slot, item });
  }
}
