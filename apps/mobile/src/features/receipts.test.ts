import { describe, expect, it } from 'vitest';

import { personal, type Space } from '../offline/collection';
import { ExpenseCategories, Expenses } from './money';
import { Receipts, parseSigned, signedToInput } from './receipts';

const household = (id: number): Space => ({ kind: 'household', id });
const setup = () => {
  const categories = new ExpenseCategories();
  categories.add(personal, 'Food', 'c1');
  categories.add(personal, 'Home', 'c2');
  const [food, home] = categories.inSpace(personal).map((c) => c.id);
  return { categories, expenses: new Expenses(categories), receipts: new Receipts(categories), food, home };
};
const item = (name: string, amount: string, categoryRow: string | null = null) => ({ name, amount, categoryRow });
const input = (items = [item('Milk', '2,50')], total = '2,50') => ({ shop: ' Corner  shop ', day: '2026-12-10', total, items });
const month = (e: Expenses) => e.rows(personal, '2026-12', { category: null, search: '' }, false);

describe('amounts with a sign', () => {
  it('reads discounts', () => {
    expect(parseSigned('2,50')).toBe(250);
    expect(parseSigned('-1,00')).toBe(-100);
    expect(parseSigned('−1.5')).toBe(-150);
    for (const bad of ['', '-', '--1', '0', '-0', '+1', 'x']) expect(parseSigned(bad), bad).toBeNull();
    expect(signedToInput(-150)).toBe('-1.50');
    expect(parseSigned(signedToInput(-150))).toBe(-150);
  });
});

describe('receipts', () => {
  it('are typed in and tidied, and bad input queues nothing', () => {
    const { receipts, food } = setup();
    const before = receipts.queued;
    expect(receipts.add(personal, { ...input(), shop: ' ' }, 'a')).toBe('shop');
    expect(receipts.add(personal, { ...input(), total: 'x' }, 'a')).toBe('amount');
    expect(receipts.add(personal, { ...input(), day: '2026-02-30' }, 'a')).toBe('day');
    expect(receipts.add(personal, input([item('', '1')]), 'a')).toBe('item');
    expect(receipts.add(personal, input([item('Milk', '0')]), 'a')).toBe('amount');
    expect(receipts.add(personal, input([item('Milk', '1', 'l-gone')]), 'a')).toBe('category');
    expect(receipts.queued).toBe(before);
    expect(receipts.add(personal, input([item('Milk', '2,50', food)]), 'r1')).toBeNull();
    expect(receipts.rows(personal, false)[0]).toMatchObject({ shop: 'Corner shop', total: 250, sum: 250, difference: 0, converted: false });
    expect(receipts.rows(personal, false)[0].items[0]).toMatchObject({ name: 'Milk', amount: 250, categoryName: 'Food' });
  });
  it('shows the difference when items do not add up and can take the item sum', () => {
    const { receipts } = setup();
    receipts.add(personal, input([item('Milk', '2,50'), item('Soap', '4'), item('Coupon', '-1')], '5'), 'r1');
    const row = receipts.rows(personal, false)[0];
    expect(row).toMatchObject({ sum: 550, difference: -50 });
    expect(receipts.useItemSum(receipts.target(row.id)!)).toBeNull();
    expect(receipts.rows(personal, false)[0]).toMatchObject({ total: 550, difference: 0 });
  });
  it('makes one expense per category, items without one go to the chosen category', () => {
    const { receipts, expenses, food, home } = setup();
    receipts.add(personal, input([item('Milk', '2,50', food), item('Bread', '1,50', food), item('Soap', '4', home), item('Bag', '0,30'), item('Coupon', '-1')], '7,30'), 'r1');
    const row = receipts.rows(personal, false)[0].id;
    expect(receipts.convert(row, { payer: null, split: null, fallback: home }, expenses)).toBeNull();
    const made = month(expenses).map((e) => [e.categoryName, e.amount, e.note]);
    expect(made.sort()).toEqual([['Food', 400, 'Corner shop'], ['Home', 330, 'Corner shop']]);
    expect(receipts.rows(personal, false)[0].converted).toBe(true);
    // Done is done: neither a second conversion nor an edit.
    expect(receipts.convert(row, { payer: null, split: null, fallback: home }, expenses)).toBe('done');
    expect(receipts.edit(receipts.target(row)!, input())).toBe('done');
    expect(month(expenses)).toHaveLength(2);
  });
  it('without items makes one expense of the total', () => {
    const { receipts, expenses } = setup();
    receipts.add(personal, input([], '19,99'), 'r1');
    expect(receipts.convert(receipts.rows(personal, false)[0].id, { payer: null, split: null, fallback: null }, expenses)).toBeNull();
    expect(month(expenses).map((e) => [e.categoryName, e.amount])).toEqual([[null, 1999]]);
  });
  it('blocks the conversion while the items do not match the total', () => {
    const { receipts, expenses } = setup();
    receipts.add(personal, input([item('Milk', '2,50')], '3'), 'r1');
    expect(receipts.convert(receipts.rows(personal, false)[0].id, { payer: null, split: null, fallback: null }, expenses)).toBe('mismatch');
    expect(month(expenses)).toEqual([]);
    expect(expenses.queued).toBe(0);
  });
  it('refuses a category that would come to nothing', () => {
    const { receipts, expenses, food } = setup();
    receipts.add(personal, input([item('Milk', '1', food), item('Coupon', '-1', food), item('Soap', '5')], '5'), 'r1');
    expect(receipts.convert(receipts.rows(personal, false)[0].id, { payer: null, split: null, fallback: null }, expenses)).toBe('amount');
    expect(month(expenses)).toEqual([]);
  });
  it('makes the same expenses under the same keys when a conversion is retried', () => {
    const a = setup();
    const b = setup();
    for (const s of [a, b]) {
      s.receipts.add(personal, input([item('Milk', '2,50')], '2,50'), 'r1');
      s.receipts.convert(s.receipts.rows(personal, false)[0].id, { payer: null, split: null, fallback: null }, s.expenses);
    }
    const key = (s: ReturnType<typeof setup>) => {
      const p = s.expenses.next();
      return p && 'create' in p ? p.create.key : null;
    };
    expect(key(a)).not.toBeNull();
    expect(key(a)).toBe(key(b));
  });
  it('passes payer and split on in a household', () => {
    const categories = new ExpenseCategories();
    const expenses = new Expenses(categories);
    const receipts = new Receipts(categories);
    receipts.add(household(1), input([], '10'), 'r1');
    expect(receipts.convert(receipts.rows(household(1), false)[0].id, { payer: 7, split: { kind: 'equal' }, fallback: null }, expenses)).toBeNull();
    expect(expenses.rows(household(1), '2026-12', { category: null, search: '' }, false)[0]).toMatchObject({ payer: 7, split: { kind: 'equal' } });
  });
  it('waits for the categories of its items before it is sent', () => {
    const { receipts, food } = setup();
    receipts.add(personal, input([item('Milk', '2,50', food)]), 'r1');
    expect(receipts.next()).toBeNull();
  });
});

describe('receipts that an AI read from a photo', () => {
  const fromServer = (read: 'reading' | 'check' | 'failed', over: Record<string, unknown> = {}) => {
    const s = setup();
    s.receipts.merge({
      id: 5,
      space: personal,
      version: 3,
      shop: 'Corner Shop',
      day: '2026-12-05',
      total: 250,
      items: [{ name: 'Milk', amount: 250 }],
      converted: false,
      read,
      photo: 9,
      ...over,
    });
    return s;
  };

  it('show where they are, and an empty day or total stays empty', () => {
    const { receipts } = fromServer('failed', { shop: '', day: '', total: 0, items: [] });
    expect(receipts.rows(personal, false)[0]).toMatchObject({ read: 'failed', shop: '', day: '', total: 0 });
  });

  it('are not turned into expenses before they are checked', () => {
    for (const read of ['reading', 'check', 'failed'] as const) {
      const { receipts, expenses } = fromServer(read);
      const row = receipts.rows(personal, false)[0].id;
      expect(receipts.convert(row, { payer: null, split: null, fallback: null }, expenses), read).toBe('unchecked');
      expect(expenses.next()).toBeNull();
    }
  });

  it('become ordinary receipts when they are saved, and can then be converted', () => {
    const { receipts, expenses } = fromServer('check');
    const row = receipts.rows(personal, false)[0].id;
    const target = receipts.target(row)!;
    expect(receipts.edit(target, { shop: 'Corner Shop', day: '2026-12-05', total: '2,50', items: [item('Milk', '2,50')], photo: 9 })).toBeNull();
    expect(receipts.rows(personal, false)[0].read).toBeNull();
    // What goes to the server never says the receipt is still being read.
    const pending = receipts.next();
    expect(pending && 'op' in pending ? pending.op : null).toMatchObject({ edit: { read: null, converted: false } });
    expect(receipts.convert(row, { payer: null, split: null, fallback: null }, expenses)).toBeNull();
  });
});

