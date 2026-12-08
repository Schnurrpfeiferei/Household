import { describe, expect, it } from 'vitest';

import {
  ANCHORS,
  AVATAR_VIEW,
  AvatarStore,
  DEFAULT_LOOK,
  EQUIPMENT_ART,
  KNOWN_OPTIONS,
  LOOK_PARTS,
  SLOTS,
  avatarFriends,
  avatarParts,
  equipmentTextKey,
  hasArt,
  insideView,
  lookTextKey,
  partBox,
  slotTextKey,
  sortEquipment,
  wornIn,
  type AvatarLook,
  type EquipmentItem,
  type Part,
} from './avatar';
import type { Creature } from './quests';

/** Every combination of the base look the server offers. */
function everyLook(): AvatarLook[] {
  let looks: Partial<AvatarLook>[] = [{}];
  for (const part of LOOK_PARTS) {
    looks = looks.flatMap((l) => KNOWN_OPTIONS[part].map((value) => ({ ...l, [part]: value })));
  }
  return looks as AvatarLook[];
}

describe('the avatar drawing', () => {
  it('draws every piece of equipment inside the view, for every base look', () => {
    const looks = everyLook();
    expect(looks.length).toBeGreaterThan(100);
    for (const [key, art] of Object.entries(EQUIPMENT_ART)) {
      for (const look of looks) {
        for (const part of avatarParts(look, [{ slot: art.slot, item: key }])) {
          // Hats, glasses and the like are inside with their lines; clothes run to the bottom edge.
          expect(insideView(partBox(part, art.slot !== 'outfit')), `${key} on ${JSON.stringify(look)}`).toBe(true);
        }
      }
    }
  });

  it('draws the bare avatar inside the view too', () => {
    for (const look of everyLook()) {
      for (const part of avatarParts(look, [])) expect(insideView(partBox(part))).toBe(true);
    }
    expect(AVATAR_VIEW.width).toBe(100);
  });

  it('puts the equipment of a slot where the body is, whatever the base look', () => {
    const head = ANCHORS.head;
    const hat = EQUIPMENT_ART.cap.parts[0] as Extract<Part, { kind: 'path' }>;
    const box = partBox(hat);
    // A hat covers the top of the head and sits on it.
    expect(box.left).toBeLessThanOrEqual(head.x - head.rx + 1);
    expect(box.right).toBeGreaterThanOrEqual(head.x + head.rx - 1);
    expect(box.bottom).toBeGreaterThan(head.y - head.ry);
    expect(box.top).toBeLessThan(head.y - head.ry);
    // Glasses sit on the eyes.
    for (const key of ['round_glasses', 'sunglasses', 'star_shades']) {
      const boxes = EQUIPMENT_ART[key].parts.map((p) => partBox(p));
      const left = Math.min(...boxes.map((b) => b.left));
      const right = Math.max(...boxes.map((b) => b.right));
      expect(left).toBeLessThan(ANCHORS.eyes[0]);
      expect(right).toBeGreaterThan(ANCHORS.eyes[1]);
      for (const b of boxes) expect(b.top).toBeLessThan(ANCHORS.eyeY + 1);
    }
  });

  it('has a drawing for each of the three slots, and the slot of the art matches', () => {
    for (const slot of SLOTS) expect(Object.values(EQUIPMENT_ART).some((a) => a.slot === slot)).toBe(true);
    expect(Object.keys(EQUIPMENT_ART).length).toBeGreaterThanOrEqual(6);
  });

  it('draws what is worn on top of the base look, and nothing for what it does not know', () => {
    const bare = avatarParts(DEFAULT_LOOK, []);
    const dressed = avatarParts(DEFAULT_LOOK, [{ slot: 'head', item: 'crown' }]);
    expect(dressed.length).toBe(bare.length + EQUIPMENT_ART.crown.parts.length);
    expect(dressed.slice(0, bare.length)).toEqual(bare);
    // An item from a newer server, or one in a slot it does not fit, is not drawn.
    expect(avatarParts(DEFAULT_LOOK, [{ slot: 'head', item: 'space_helmet' }])).toEqual(bare);
    expect(avatarParts(DEFAULT_LOOK, [{ slot: 'face', item: 'crown' }])).toEqual(bare);
    // A cape goes behind the body, everything else in front of it.
    const caped = avatarParts(DEFAULT_LOOK, [{ slot: 'outfit', item: 'cape' }]);
    expect(caped[0]).toEqual(EQUIPMENT_ART.cape.parts[0]);
    // A look value from a newer server still draws.
    expect(avatarParts({ ...DEFAULT_LOOK, skin: 'blue', hair_style: 'mohawk', hair_color: 'green', face: 'x' }, []).length).toBeGreaterThan(5);
  });

  it('falls back to general texts for keys it has no words for', () => {
    expect(hasArt('cap')).toBe(true);
    expect(hasArt('space_helmet')).toBe(false);
    expect(equipmentTextKey('cap')).toBe('equipment-cap');
    expect(equipmentTextKey('space_helmet')).toBe('equipment-unknown');
    expect(lookTextKey('skin', 'tan')).toBe('avatar-skin-tan');
    expect(lookTextKey('hair_style', 'mohawk')).toBe('avatar-hair_style-unknown');
    expect(slotTextKey('head')).toBe('avatar-slot-head');
    expect(slotTextKey('feet')).toBe('avatar-slot-unknown');
  });
});

const item = (key: string, slot: EquipmentItem['slot'], rarity: EquipmentItem['rarity'], count: number): EquipmentItem => ({ key, slot, rarity, season: null, count, first_at_ms: count ? 1 : null });

describe('equipment lists', () => {
  it('lists found items first, then rarer first, within one slot', () => {
    const list = [item('a', 'head', 'common', 0), item('b', 'head', 'rare', 1), item('c', 'head', 'common', 2), item('d', 'face', 'epic', 1), item('e', 'head', 'legendary', 0)];
    expect(sortEquipment(list, 'head').map((e) => e.key)).toEqual(['b', 'c', 'e', 'a']);
    expect(sortEquipment(list, 'outfit')).toEqual([]);
    expect(wornIn([{ slot: 'head', item: 'b' }], 'head')).toBe('b');
    expect(wornIn([{ slot: 'head', item: 'b' }], 'face')).toBeNull();
  });
});

const creature = (species: string, count: number, first: number | null, companion = false): Creature => ({
  species,
  rarity: 'common',
  element: 'fire',
  count,
  season: null,
  first_at_ms: first,
  level: 1,
  experience: 0,
  next_level_experience: 20,
  stats: { health: 1, attack: 1, defense: 1, speed: 1 },
  bonus: { health: 0, attack: 0, defense: 0, speed: 0 },
  companion,
});

describe('the avatar friends', () => {
  it('are the companion first, then the creatures found most recently', () => {
    const list = [creature('a', 1, 10), creature('b', 1, 30), creature('c', 0, null), creature('d', 2, 20, true), creature('e', 1, 5)];
    expect(avatarFriends(list).map((c) => c.species)).toEqual(['d', 'b', 'a']);
    expect(avatarFriends(list, 2).map((c) => c.species)).toEqual(['d', 'b']);
    // Without a companion, the latest ones.
    expect(avatarFriends(list.map((c) => ({ ...c, companion: false }))).map((c) => c.species)).toEqual(['b', 'd', 'a']);
    expect(avatarFriends(null)).toEqual([]);
  });
});

describe('the avatar store', () => {
  const state = { look: DEFAULT_LOOK, options: { skin: ['light'], hair_style: ['short'], hair_color: ['black'], face: ['smile'] }, worn: [], equipment: [] };

  it('keeps what it had when the server cannot be reached', async () => {
    let up = true;
    const http = (async () => {
      if (!up) throw new Error('network');
      return state;
    }) as never;
    const store = new AvatarStore(http);
    expect(store.data).toBeNull();
    await store.load();
    expect(store.data).toEqual(state);
    up = false;
    await store.load();
    expect(store.data).toEqual(state);
  });

  it('sends the look and what is worn, and keeps the answer', async () => {
    const calls: unknown[] = [];
    const http = (async (method: string, path: string, body?: unknown) => {
      calls.push({ method, path, body });
      return { ...state, worn: [{ slot: 'head', item: 'cap' }] };
    }) as never;
    const store = new AvatarStore(http);
    await store.setLook({ ...DEFAULT_LOOK, skin: 'tan' });
    await store.wear('head', 'cap');
    await store.wear('head', null);
    expect(calls).toEqual([
      { method: 'PUT', path: '/api/avatar/look', body: { ...DEFAULT_LOOK, skin: 'tan' } },
      { method: 'PUT', path: '/api/avatar/worn', body: { slot: 'head', item: 'cap' } },
      { method: 'PUT', path: '/api/avatar/worn', body: { slot: 'head', item: null } },
    ]);
    expect(store.data?.worn).toEqual([{ slot: 'head', item: 'cap' }]);
  });
});
