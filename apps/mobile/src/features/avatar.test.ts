import { describe, expect, it } from 'vitest';

import { AvatarStore, DEFAULT_LOOK, STARTER_WORN, SLOTS, avatarFriends, isOwned, itemsOf, wornIn, type AvatarState, type WardrobeItem } from './avatar';
import type { Creature } from './quests';

const wardrobe = (key: string, slot: WardrobeItem['slot'], owned: boolean): WardrobeItem => ({ key, slot, rarity: 'common', season: null, default_unlocked: false, owned, first_at_ms: null });
const avatar: AvatarState = {
  look: DEFAULT_LOOK,
  options: { skin: [DEFAULT_LOOK.skin], hair_color: [DEFAULT_LOOK.hair_color] },
  worn: STARTER_WORN,
  items: [wardrobe('top_tank', 'top', false), wardrobe('top_plain_tshirt', 'top', true), wardrobe('hair_short', 'hair', true)],
};

describe('the wardrobe', () => {
  it('has the four slots of the server and never a face', () => {
    expect(SLOTS).toEqual(['hair', 'top', 'bottom', 'shoes']);
    expect(STARTER_WORN.map((w) => w.slot)).toEqual(SLOTS);
  });

  it('tells what is worn in a slot and what is owned', () => {
    expect(wornIn(STARTER_WORN, 'top')).toBe('top_plain_tshirt');
    expect(wornIn([], 'shoes')).toBeNull();
    expect(isOwned(avatar, 'top_plain_tshirt')).toBe(true);
    expect(isOwned(avatar, 'top_tank')).toBe(false);
    // A key of a newer server is not owned, and nothing is owned before the server answers.
    expect(isOwned(avatar, 'top_cape')).toBe(false);
    expect(isOwned(null, 'top_plain_tshirt')).toBe(false);
    expect(itemsOf(avatar, 'top').map((i) => i.key)).toEqual(['top_tank', 'top_plain_tshirt']);
    expect(itemsOf(null, 'top')).toEqual([]);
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
  const state = { look: DEFAULT_LOOK, options: { skin: ['#F4C7A4'], hair_color: ['#7A4E32'] }, worn: STARTER_WORN, items: [] };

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
      return { ...state, worn: [{ slot: 'top', item: 'top_plain_tshirt_navy' }] };
    }) as never;
    const store = new AvatarStore(http);
    await store.setLook({ ...DEFAULT_LOOK, skin: '#E0A878' });
    await store.wear('top', 'top_plain_tshirt_navy');
    await store.wear('shoes', null);
    expect(calls).toEqual([
      { method: 'PUT', path: '/api/avatar/look', body: { ...DEFAULT_LOOK, skin: '#E0A878' } },
      { method: 'PUT', path: '/api/avatar/worn', body: { slot: 'top', item: 'top_plain_tshirt_navy' } },
      { method: 'PUT', path: '/api/avatar/worn', body: { slot: 'shoes', item: null } },
    ]);
    expect(store.data?.worn).toEqual([{ slot: 'top', item: 'top_plain_tshirt_navy' }]);
  });
});
