import { describe, expect, it } from 'vitest';

import { Inventory, type Item, type Space } from './store';

const personal: Space = { kind: 'personal' };
const home = (id: number): Space => ({ kind: 'household', id });
const item = (id: number, name: string, version: number, space: Space = personal): Item => ({
  id,
  space,
  name,
  quantity: 1,
  version,
});

const names = (inv: Inventory, space: Space = personal, query = '') =>
  inv.rows(space, query, true).rows.map((r) => r.name);

describe('an item made offline', () => {
  it('shows at once, and a later edit follows it to the server id', () => {
    const inv = new Inventory();
    expect(inv.add(personal, { name: ' Drill ', quantity: 1 }, 'k1')).toBeNull();
    const [row] = inv.rows(personal, '', true).rows;
    expect(row).toMatchObject({ name: 'Drill', waiting: true });

    // Edited before the server has answered the create.
    const target = inv.target(row.id)!;
    inv.edit(target, { name: 'Drill', quantity: 2 });

    const create = inv.nextRequest();
    expect(create).toHaveProperty('create');
    inv.sent({ ...item(7, 'Drill', 1), quantity: 1 });

    // The queued edit now addresses the item by its server id.
    expect(inv.nextRequest()).toEqual({
      update: { item: 7, fields: { name: 'Drill', place: null, note: null, quantity: 2 } },
    });
  });

  it('drops a change to an item the server refused to create', () => {
    const inv = new Inventory();
    inv.add(personal, { name: 'Saw', quantity: 1 }, 'k1');
    const target = inv.target(inv.rows(personal, '', true).rows[0].id)!;
    inv.edit(target, { name: 'Saw', quantity: 3 });
    inv.refused(); // the create
    expect(inv.nextRequest()).toBeNull();
    expect(names(inv)).toEqual([]);
  });
});

describe('what the server says', () => {
  it('keeps the newer version of an item', () => {
    const inv = new Inventory();
    inv.fetched({ items: [item(1, 'New', 5)], head: 5 });
    inv.fetched({ items: [item(1, 'Old', 3)], head: 5 });
    expect(names(inv)).toEqual(['New']);
  });

  it('never shows a deleted item, and a deletion made here hides it at once', () => {
    const inv = new Inventory();
    inv.fetched({ items: [item(1, 'A', 1), item(2, 'B', 1), { ...item(3, '', 2), deleted: true }], head: 2 });
    expect(names(inv)).toEqual(['A', 'B']);
    inv.delete(inv.target('s1')!);
    expect(names(inv)).toEqual(['B']);
  });
});

describe('households', () => {
  it('forgets what belongs to a household that was left', () => {
    const inv = new Inventory();
    inv.householdsAre([1, 2]);
    inv.fetched({ items: [item(1, 'Shared', 1, home(1)), item(2, 'Mine', 1)], head: 2 });
    inv.householdsAre([2]);
    expect(names(inv, home(1))).toEqual([]);
    expect(names(inv)).toEqual(['Mine']);
  });

  it('asks for everything again after joining one, and not otherwise', () => {
    const inv = new Inventory();
    inv.fetched({ items: [], head: 9 });
    expect(inv.householdsAre([1])).toBe(true);
    expect(inv.since).toBe(0);
    expect(inv.householdsAre([1])).toBe(false);
  });

  it('starts afresh for another person', () => {
    const inv = new Inventory();
    inv.belongTo(1);
    inv.fetched({ items: [item(1, 'A', 1)], head: 1 });
    inv.belongTo(1);
    expect(names(inv)).toEqual(['A']);
    inv.belongTo(2);
    expect(names(inv)).toEqual([]);
  });
});

describe('checking what was entered', () => {
  it.each([
    [{ name: '   ', quantity: 1 }, 'name'],
    [{ name: 'Hammer', quantity: 0 }, 'quantity'],
    [{ name: 'Hammer', quantity: 1.5 }, 'quantity'],
    [{ name: 'Hammer', quantity: 1, place: 'x'.repeat(201) }, 'too-long'],
    [{ name: 'Ham\nmer', quantity: 1 }, 'name'],
  ])('refuses %j', (fields, problem) => {
    const inv = new Inventory();
    expect(inv.add(personal, fields, 'k')).toBe(problem);
    expect(inv.queued).toBe(0);
  });
});

describe('search', () => {
  it('needs every word, in the name, place or note, ignoring case', () => {
    const inv = new Inventory();
    inv.add(personal, { name: 'Cordless drill', place: 'Garage', quantity: 1 }, 'a');
    inv.add(personal, { name: 'Candles', place: 'Kitchen drawer', quantity: 4 }, 'b');
    expect(names(inv, personal, 'DRILL garage')).toEqual(['Cordless drill']);
    expect(names(inv, personal, 'drill kitchen')).toEqual([]);
    expect(inv.rows(personal, 'drill kitchen', true).total).toBe(2);
  });
});
