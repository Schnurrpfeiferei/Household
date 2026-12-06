import { describe, expect, it } from 'vitest';

import { SECTIONS, sectionOf } from './aisles';
import { ALL, STANDARD, find, group, loadChoice, saveChoice, search } from './supermarkets';

describe('routes', () => {
  it('give every section exactly once, with other last', () => {
    for (const shop of ALL) {
      expect([...shop.route].sort()).toEqual([...SECTIONS].sort());
      expect(shop.route[shop.route.length - 1]).toBe('other');
      expect(shop.source === 'standard' || shop.source === 'estimate').toBe(true);
      expect(shop.id).toMatch(/^[a-z0-9-]{1,40}$/);
    }
  });
  it('are searched by name, and the standard route stays', () => {
    expect(search('aL').map((s) => s.id)).toEqual(['standard', 'aldi']);
    expect(search('').length).toBe(ALL.length);
    expect(search('zzz').map((s) => s.id)).toEqual(['standard']);
  });
});

describe('grouping', () => {
  const names = ['Milk', 'Apples', 'Zorblax', 'Bread', 'Pasta', 'Soap'];
  const by = (shop: (typeof ALL)[number]) => group(names, sectionOf, shop).map((g) => g.section);
  it('follows the route and puts unknown items last without hiding any', () => {
    expect(by(STANDARD)).toEqual(['produce', 'bakery', 'dairy', 'dry', 'household', 'other']);
    expect(group(names, sectionOf, STANDARD).flatMap((g) => g.rows).sort()).toEqual([...names].sort());
  });
  it('reorders the groups when the shop changes, not the items', () => {
    const aldi = find('aldi')!;
    expect(by(aldi)).not.toEqual(by(STANDARD));
    expect(by(aldi).slice().sort()).toEqual(by(STANDARD).slice().sort());
    expect(group(names, sectionOf, aldi).flatMap((g) => g.rows).sort()).toEqual([...names].sort());
  });
});

describe('the saved choice', () => {
  const memory = () => {
    const data: Record<string, string> = {};
    return { getItem: async (k: string) => data[k] ?? null, setItem: async (k: string, v: string) => void (data[k] = v) };
  };
  it('is kept and read back, and falls back to the standard route', async () => {
    const storage = memory();
    expect((await loadChoice(storage)).id).toBe('standard');
    await saveChoice(storage, find('rewe')!);
    expect((await loadChoice(storage)).id).toBe('rewe');
    await storage.setItem('household.supermarket', 'gone');
    expect((await loadChoice(storage)).id).toBe('standard');
  });
  it('survives a broken store', async () => {
    const broken = { getItem: async () => Promise.reject(new Error('x')), setItem: async () => Promise.reject(new Error('x')) };
    expect((await loadChoice(broken)).id).toBe('standard');
    await expect(saveChoice(broken, STANDARD)).resolves.toBeUndefined();
  });
});
