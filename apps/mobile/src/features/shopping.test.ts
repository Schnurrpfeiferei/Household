import { describe, expect, it } from 'vitest';

import { personal } from '../offline/collection';
import { ShoppingItems, ShoppingLists, addRecipe, mergesWith, tidy } from './shopping';

const make = () => {
  const lists = new ShoppingLists();
  const items = new ShoppingItems(lists);
  lists.add(personal, 'Weekly', 'list-a');
  const row = lists.inSpace(personal)[0].id;
  return { lists, items, row };
};

describe('adding lines', () => {
  it('merges 200 g flour and 100 g flour into one line of 300 g', () => {
    const { items, row } = make();
    expect(items.add(personal, row, { name: 'Flour', amount: 200, unit: 'g' }, 'k1')).toBeNull();
    expect(items.add(personal, row, { name: ' flour ', amount: 100, unit: 'g' }, 'k2')).toBeNull();
    const lines = items.lines(row, false);
    expect(lines).toHaveLength(1);
    expect(lines[0]).toMatchObject({ name: 'Flour', amount: 300, unit: 'g' });
  });
  it('keeps cups and grams apart', () => {
    const { items, row } = make();
    items.add(personal, row, { name: 'Flour', amount: 200, unit: 'g' }, 'k1');
    items.add(personal, row, { name: 'Flour', amount: 1, unit: 'cup' }, 'k2');
    expect(items.lines(row, false)).toHaveLength(2);
  });
  it('does not merge a line with an amount into one without, or into a ticked one', () => {
    const { items, row } = make();
    items.add(personal, row, { name: 'Salt' }, 'k1');
    items.add(personal, row, { name: 'Salt', amount: 1, unit: 'tsp' }, 'k2');
    expect(items.lines(row, false)).toHaveLength(2);
    items.add(personal, row, { name: 'Salt' }, 'k3');
    expect(items.lines(row, false)).toHaveLength(2);
    const first = items.lines(row, false).find((l) => l.amount === null)!;
    items.tick(items.target(first.id)!, true);
    items.add(personal, row, { name: 'Salt' }, 'k4');
    expect(items.lines(row, false)).toHaveLength(3);
  });
  it('refuses what the server refuses and queues nothing', () => {
    const { items, row } = make();
    const before = items.queued;
    expect(items.add(personal, row, { name: ' ' }, 'a')).toBe('name');
    expect(items.add(personal, row, { name: 'x', amount: 0 }, 'a')).toBe('amount');
    expect(items.add(personal, row, { name: 'x', amount: 1, unit: 'bucket' }, 'a')).toBe('unit');
    expect(items.add(personal, row, { name: 'x', amount: null, unit: 'g' }, 'a')).toBe('unit');
    expect(items.add(personal, 'sNaN', { name: 'x' }, 'a')).toBe('list');
    expect(items.queued).toBe(before);
  });
});

describe('the basket', () => {
  it('ticks, sorts open lines first and clears the ticked ones', () => {
    const { items, row } = make();
    items.add(personal, row, { name: 'Bread' }, 'k1');
    items.add(personal, row, { name: 'Apples' }, 'k2');
    const bread = items.lines(row, false).find((l) => l.name === 'Bread')!;
    items.tick(items.target(bread.id)!, true);
    expect(items.lines(row, false).map((l) => l.name)).toEqual(['Apples', 'Bread']);
    expect(items.open(row)).toBe(1);
    expect(items.clearTicked(row)).toBe(1);
    expect(items.lines(row, false).map((l) => l.name)).toEqual(['Apples']);
  });
  it('reports lists with open lines for Today', () => {
    const { items, lists, row } = make();
    expect(items.withOpen()).toEqual([]);
    items.add(personal, row, { name: 'Bread' }, 'k1');
    lists.add(personal, 'Empty', 'list-b');
    expect(items.withOpen().map((l) => [l.name, l.open])).toEqual([['Weekly', 1]]);
  });
});

describe('offline order', () => {
  it('sends a line for a list made here only after the list', () => {
    const { items, lists, row } = make();
    items.add(personal, row, { name: 'Bread' }, 'k1');
    expect(items.next()).toBeNull();
    lists.sent({ id: 7, space: personal, name: 'Weekly', version: 1 });
    const next = items.next();
    expect(next && 'create' in next && next.create.key).toBe('k1');
    const request = items.request(next!);
    expect(request.body).toMatchObject({ list: 7, name: 'Bread', key: 'k1' });
  });
});

describe('rules shared with the server', () => {
  it('compares lines like the server does', () => {
    const f = { name: 'Flour', amount: 1, unit: 'g', ticked: false };
    expect(mergesWith(f, { ...f, name: 'F l o u r' })).toBe(true);
    expect(mergesWith(f, { ...f, amount: null, unit: null })).toBe(false);
    expect(tidy({ name: 'x', amount: 0.00001, ticked: false })).toEqual({ refusal: 'amount' });
  });
});

describe('a recipe on a list', () => {
  const ok = async () => ({ added: 2, merged: 1 });
  it('needs a connection', async () => {
    expect(await addRecipe({ list: 1, recipe: 2, servings: null, offline: true, language: 'en' }, ok)).toBe('offline');
  });
  it('waits for the server to know both', async () => {
    expect(await addRecipe({ list: null, recipe: 2, servings: null, offline: false, language: 'en' }, ok)).toBe('waiting');
  });
  it('reports the server answer and failures', async () => {
    expect(await addRecipe({ list: 1, recipe: 2, servings: 4, offline: false, language: 'en' }, ok)).toEqual({ added: 2, merged: 1, skipped: [] });
    expect(await addRecipe({ list: 1, recipe: 2, servings: 4, offline: false, language: 'en' }, async () => Promise.reject(new Error('x')))).toBe('failed');
  });
});

describe('shops', () => {
  it('moves lines to a shop and back, and never merges into a moved line', () => {
    const { items, row } = make();
    items.add(personal, row, { name: 'Flour', amount: 200, unit: 'g' }, 'k1');
    const id = items.lines(row, false)[0].id;
    items.move([id], 'aldi');
    expect(items.lines(row, false)[0].shop).toBe('aldi');
    expect(items.shopsOn(row)).toEqual(['aldi']);
    items.add(personal, row, { name: 'Flour', amount: 100, unit: 'g' }, 'k2');
    expect(items.lines(row, false)).toHaveLength(2);
    items.move([id], null);
    expect(items.shopsOn(row)).toEqual([]);
    items.add(personal, row, { name: 'Flour', amount: 50, unit: 'g' }, 'k3');
    expect(items.lines(row, false)).toHaveLength(2);
  });
  it('sends the shop to the server', () => {
    const { items, lists, row } = make();
    items.add(personal, row, { name: 'Tea' }, 'k1');
    lists.sent({ id: 3, space: personal, name: 'Weekly', version: 1 });
    items.move([items.lines('s3', false)[0].id], 'rewe');
    const create = items.next()!;
    expect(items.request(create).body).toMatchObject({ shop: null, list: 3 });
    items.sent({ id: 8, space: personal, list: 3, name: 'Tea', ticked: false, version: 1 } as never);
    const edit = items.next()!;
    expect(items.request(edit).body).toMatchObject({ shop: 'rewe' });
  });
});
