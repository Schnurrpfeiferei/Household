import { describe, expect, it } from 'vitest';

import { personal, type Space } from '../offline/collection';
import type { Split } from './money';
import { BUILT_IN_CATEGORIES, Budgets, ExpenseCategories, budgetLines, budgetStatus, balances, checkSplit, parsePercent, settle, shares, cachedCurrency, loadSeeded, rememberCurrency, saveSeeded, Expenses, centsToInput, formatMoney, monthOf, parseMoney, shiftMonth, stableKey, summarize } from './money';

const household = (id: number): Space => ({ kind: 'household', id });
const setup = () => {
  const categories = new ExpenseCategories();
  return { categories, expenses: new Expenses(categories) };
};
const none = { category: null, search: '' } as const;
const input = (amount: string, day = '2026-12-07', categoryRow: string | null = null, note = '') => ({ amount, day, note, categoryRow });

describe('amounts', () => {
  it('reads the usual ways to type money as whole cents', () => {
    expect(parseMoney('12,50')).toBe(1250);
    expect(parseMoney('12.5')).toBe(1250);
    expect(parseMoney('1.234,56')).toBe(123456);
    expect(parseMoney('12')).toBe(1200);
    expect(parseMoney(' 0,05 ')).toBe(5);
    expect(parseMoney('0.10')).toBe(10);
  });
  it('refuses the rest', () => {
    for (const bad of ['', 'abc', '0', '0,00', '-5', '+5', '1.234', '12,345', '1,234.56', '1 234,56', '12,', ',5', '1.2.3', '1e3', '99999999999.99']) {
      expect(parseMoney(bad), bad).toBeNull();
    }
  });
  it('adds exactly', () => {
    expect(parseMoney('0.10')! + parseMoney('0.20')!).toBe(30);
    expect(formatMoney(parseMoney('0.10')! + parseMoney('0.20')!, 'EUR', 'en')).toBe('€0.30');
    expect(formatMoney(123456, 'EUR', 'de')).toContain('1.234,56');
    expect(centsToInput(1205)).toBe('12.05');
    expect(parseMoney(centsToInput(1205))).toBe(1205);
  });
  it('shifts months', () => {
    expect(shiftMonth('2026-12', 1)).toBe('2027-01');
    expect(shiftMonth('2026-01', -1)).toBe('2025-12');
    expect(monthOf('2026-12-07')).toBe('2026-12');
  });
});

describe('categories', () => {
  it('seeds a new space once, with the same keys on every device', () => {
    const a = setup();
    const seeded = new Set<string>();
    expect(a.categories.seed(personal, (k) => `n-${k}`, seeded)).toBe(true);
    expect(a.categories.inSpace(personal)).toHaveLength(BUILT_IN_CATEGORIES.length);
    expect(a.categories.seed(personal, (k) => k, seeded)).toBe(false);
    const b = setup();
    b.categories.seed(personal, (k) => `n-${k}`, new Set());
    const keys = (c: ExpenseCategories) => c.entries().map((e) => ('local' in e.target ? e.target.local : '')).sort();
    expect(keys(a.categories)).toEqual(keys(b.categories));
    // Another space makes other keys; people may delete them all and none come back.
    const home = setup();
    home.categories.seed(household(3), (k) => k, new Set());
    expect(keys(home.categories)).not.toEqual(keys(a.categories));
    for (const c of a.categories.inSpace(personal)) a.categories.remove(a.categories.target(c.id)!);
    expect(a.categories.seed(personal, (k) => k, seeded)).toBe(false);
  });
  it('makes keys that look like identifiers', () => {
    expect(stableKey('a')).toMatch(/^[0-9a-f]{8}-[0-9a-f]{4}-4[0-9a-f]{3}-a[0-9a-f]{3}-[0-9a-f]{12}$/);
    expect(stableKey('a')).not.toBe(stableKey('b'));
  });
  it('tidies and refuses names', () => {
    const { categories } = setup();
    expect(categories.add(personal, '  Pets   food ', 'k1')).toBeNull();
    expect(categories.inSpace(personal)[0].name).toBe('Pets food');
    expect(categories.add(personal, '   ', 'k2')).toBe('name');
  });
});

describe('expenses', () => {
  it('adds, edits and removes, and refuses bad input without queueing', () => {
    const { expenses } = setup();
    const before = expenses.queued;
    expect(expenses.add(personal, input('abc'), 'a')).toBe('amount');
    expect(expenses.add(personal, input('1', '2026-02-30'), 'a')).toBe('day');
    expect(expenses.queued).toBe(before);
    expect(expenses.add(personal, input('12,50', '2026-12-07', null, ' bread '), 'e1')).toBeNull();
    const [row] = expenses.rows(personal, '2026-12', none, false);
    expect(row).toMatchObject({ amount: 1250, note: 'bread', category: null });
    expect(expenses.edit(expenses.target(row.id)!, input('13', '2026-12-08'))).toBeNull();
    expect(expenses.rows(personal, '2026-12', none, false)[0]).toMatchObject({ amount: 1300, day: '2026-12-08' });
    expenses.remove(expenses.target(row.id)!);
    expect(expenses.rows(personal, '2026-12', none, false)).toEqual([]);
  });
  it('shows a month with total, categories and filters', () => {
    const { categories, expenses } = setup();
    categories.add(personal, 'Groceries', 'c1');
    categories.add(personal, 'Fun', 'c2');
    const [fun, groceries] = categories.inSpace(personal).map((c) => c.id);
    expenses.add(personal, input('0.10', '2026-12-01', groceries, 'milk'), 'e1');
    expenses.add(personal, input('0.20', '2026-12-02', groceries, 'bread'), 'e2');
    expenses.add(personal, input('5', '2026-12-03', fun, 'cinema'), 'e3');
    expenses.add(personal, input('7', '2026-12-04'), 'e4');
    expenses.add(personal, input('9', '2026-11-30', fun), 'e5');
    const month = expenses.rows(personal, '2026-12', none, false);
    expect(month.map((r) => r.day)).toEqual(['2026-12-04', '2026-12-03', '2026-12-02', '2026-12-01']);
    const sum = summarize(month);
    expect(sum.total).toBe(1230);
    expect(sum.byCategory.map((c) => [c.name, c.cents])).toEqual([[null, 700], ['Fun', 500], ['Groceries', 30]]);
    expect(expenses.rows(personal, '2026-12', { category: groceries, search: '' }, false)).toHaveLength(2);
    expect(expenses.rows(personal, '2026-12', { category: 'none', search: '' }, false)).toHaveLength(1);
    expect(expenses.rows(personal, '2026-12', { category: null, search: 'CINE' }, false)).toHaveLength(1);
    expect(expenses.rows(personal, '2026-12', { category: null, search: 'groc bread' }, false)).toHaveLength(1);
    expect(expenses.rows(household(1), '2026-12', none, false)).toEqual([]);
  });
  it('keeps no category when its category is deleted', () => {
    const { categories, expenses } = setup();
    categories.add(personal, 'Fun', 'c1');
    const fun = categories.inSpace(personal)[0].id;
    expenses.add(personal, input('5', '2026-12-03', fun), 'e1');
    categories.remove(categories.target(fun)!);
    expect(expenses.rows(personal, '2026-12', none, false)[0]).toMatchObject({ category: null, categoryName: null });
  });
  it('only takes categories of its own space', () => {
    const { categories, expenses } = setup();
    categories.add(personal, 'Mine', 'c1');
    const mine = categories.inSpace(personal)[0].id;
    expect(expenses.add(household(2), input('5', '2026-12-03', mine), 'e1')).toBe('category');
  });
  it('waits for its category before it is sent', () => {
    const { categories, expenses } = setup();
    categories.add(personal, 'Fun', 'c1');
    expenses.add(personal, input('5', '2026-12-03', categories.inSpace(personal)[0].id), 'e1');
    expect(expenses.next()).toBeNull();
  });
});

describe('memory', () => {
  const memory = () => {
    const data = new Map<string, string>();
    return { getItem: async (k: string) => data.get(k) ?? null, setItem: async (k: string, v: string) => void data.set(k, v) };
  };
  it('remembers a currency per space and falls back to the euro', async () => {
    const m = memory();
    expect(await cachedCurrency(personal, m)).toBe('EUR');
    await rememberCurrency(household(2), 'USD', m);
    expect(await cachedCurrency(household(2), m)).toBe('USD');
    expect(await cachedCurrency(personal, m)).toBe('EUR');
    await m.setItem('money-currency:personal', 'XXX');
    expect(await cachedCurrency(personal, m)).toBe('EUR');
  });
  it('remembers which spaces were seeded', async () => {
    const m = memory();
    expect((await loadSeeded(m)).size).toBe(0);
    await saveSeeded(new Set(['personal']), m);
    expect([...(await loadSeeded(m))]).toEqual(['personal']);
    await m.setItem('money-seeded', 'not json');
    expect((await loadSeeded(m)).size).toBe(0);
  });
});

describe('sharing', () => {
  const sum = (m: Map<number, number>) => [...m.values()].reduce((a, b) => a + b, 0);
  it('splits equally, for the others, alone and by percent, and every cent counts', () => {
    const members = [1, 2, 3];
    expect([...shares(1000, 1, { kind: 'equal' }, members)]).toEqual([[1, 334], [2, 333], [3, 333]]);
    expect([...shares(1000, 1, { kind: 'others' }, members)]).toEqual([[2, 500], [3, 500]]);
    expect([...shares(1000, 2, null, members)]).toEqual([[2, 1000]]);
    expect([...shares(1000, 2, { kind: 'alone' }, members)]).toEqual([[2, 1000]]);
    expect([...shares(3001, 1, { kind: 'percent', shares: [{ user: 1, bp: 3333 }, { user: 2, bp: 6667 }] }, members)]).toEqual([[1, 1000], [2, 2001]]);
    // A household of one pays for the others alone.
    expect([...shares(500, 1, { kind: 'others' }, [1])]).toEqual([[1, 500]]);
    for (let amount = 1; amount < 400; amount += 7) {
      const splits: Split[] = [{ kind: 'equal' }, { kind: 'others' }, { kind: 'percent', shares: [{ user: 1, bp: 3333 }, { user: 2, bp: 3333 }, { user: 3, bp: 3334 }] }];
      for (const split of splits) {
        expect(sum(shares(amount, 2, split, members))).toBe(amount);
      }
    }
  });
  it('checks and reads percentages', () => {
    const p = (...bps: number[]) => ({ kind: 'percent' as const, shares: bps.map((bp, i) => ({ user: i + 1, bp })) });
    expect(checkSplit(p(5000, 5000))).toBeNull();
    expect(checkSplit(p(6000, 3000))).toBe('sum');
    expect(checkSplit(p(6000, 5000))).toBe('sum');
    expect(checkSplit(p())).toBe('people');
    expect(checkSplit({ kind: 'percent', shares: [{ user: 1, bp: 5000 }, { user: 1, bp: 5000 }] })).toBe('people');
    expect(checkSplit({ kind: 'equal' })).toBeNull();
    expect(parsePercent('33,33')).toBe(3333);
    expect(parsePercent('50')).toBe(5000);
    expect(parsePercent('33.5')).toBe(3350);
    for (const bad of ['', '0', '101', '-1', '1.234', 'x']) expect(parsePercent(bad), bad).toBeNull();
  });
  it('refuses a split that does not add up, and ignores both in a personal space', () => {
    const { expenses } = setup();
    const home = household(1);
    const bad = { kind: 'percent' as const, shares: [{ user: 1, bp: 6000 }] };
    expect(expenses.add(home, { ...input('5'), payer: 1, split: bad }, 'a')).toBe('split');
    expect(expenses.add(home, { ...input('5'), payer: 1, split: { kind: 'equal' } }, 'b')).toBeNull();
    expect(expenses.rows(home, '2026-12', none, false)[0]).toMatchObject({ payer: 1, split: { kind: 'equal' } });
    expect(expenses.add(personal, { ...input('5'), payer: 1, split: { kind: 'equal' } }, 'c')).toBeNull();
    expect(expenses.rows(personal, '2026-12', none, false)[0]).toMatchObject({ payer: null, split: null });
  });
  it('works out who owes whom, and following the payments zeroes every balance', () => {
    const members = [1, 2, 3, 4];
    const list = [
      { amount: 9000, payer: 1, split: { kind: 'equal' as const } },
      { amount: 2500, payer: 2, split: { kind: 'others' as const } },
      { amount: 1001, payer: 3, split: { kind: 'percent' as const, shares: [{ user: 1, bp: 3333 }, { user: 4, bp: 6667 }] } },
      { amount: 700, payer: 4, split: null },
    ];
    const net = balances(list, members);
    expect([...net.values()].reduce((a, b) => a + b, 0)).toBe(0);
    const payments = settle(net);
    expect(payments.length).toBeLessThanOrEqual(members.length - 1);
    const after = new Map(net);
    for (const p of payments) {
      expect(p.cents).toBeGreaterThan(0);
      after.set(p.from, after.get(p.from)! + p.cents);
      after.set(p.to, after.get(p.to)! - p.cents);
    }
    expect([...after.values()]).toEqual([0, 0, 0, 0]);
    // Two people: one payment.
    expect(settle(balances([{ amount: 1000, payer: 1, split: { kind: 'equal' } }], [1, 2]))).toEqual([{ from: 2, to: 1, cents: 500 }]);
    expect(settle(balances([{ amount: 1000, payer: 1, split: null }], [1, 2]))).toEqual([]);
  });
});

describe('budgets', () => {
  const build = () => {
    const categories = new ExpenseCategories();
    return { categories, expenses: new Expenses(categories), budgets: new Budgets(categories) };
  };
  it('sets, changes and deletes budgets, one per category', () => {
    const { categories, budgets } = build();
    categories.add(personal, 'Fun', 'c1');
    const fun = categories.inSpace(personal)[0].id;
    expect(budgets.set(personal, null, '800', 'b1')).toBeNull();
    expect(budgets.set(personal, fun, '50,00', 'b2')).toBeNull();
    expect(budgets.rows(personal, false).map((r) => [r.name, r.amount])).toEqual([[null, 80000], ['Fun', 5000]]);
    // Setting again changes the one there is.
    expect(budgets.set(personal, fun, '60', 'b3')).toBeNull();
    expect(budgets.rows(personal, false).map((r) => r.amount)).toEqual([80000, 6000]);
    expect(budgets.set(personal, null, 'abc', 'b4')).toBe('amount');
    expect(budgets.set(personal, null, '0', 'b4')).toBe('amount');
    budgets.remove(budgets.target(budgets.rows(personal, false)[0].id)!);
    expect(budgets.rows(personal, false)).toHaveLength(1);
    expect(budgets.set(household(1), fun, '5', 'b5')).toBe('category');
  });
  it('goes with its category', () => {
    const { categories, budgets } = build();
    categories.add(personal, 'Fun', 'c1');
    const fun = categories.inSpace(personal)[0].id;
    budgets.set(personal, fun, '50', 'b1');
    categories.remove(categories.target(fun)!);
    expect(budgets.rows(personal, false)).toEqual([]);
  });
  it('compares with what was spent, from expenses only, and says it in words', () => {
    const { categories, expenses, budgets } = build();
    categories.add(personal, 'Fun', 'c1');
    categories.add(personal, 'Food', 'c2');
    const [food, fun] = categories.inSpace(personal).map((c) => c.id);
    budgets.set(personal, null, '100', 'b1');
    budgets.set(personal, fun, '50', 'b2');
    budgets.set(personal, food, '10', 'b3');
    expenses.add(personal, input('45', '2026-12-03', fun), 'e1');
    expenses.add(personal, input('20', '2026-12-04', food), 'e2');
    expenses.add(personal, input('40', '2026-11-04', food), 'e3');
    const lines = budgetLines(budgets.rows(personal, false), summarize(expenses.rows(personal, '2026-12', none, false)));
    expect(lines.map((l) => [l.name, l.spent, l.state, l.percent, l.left])).toEqual([
      [null, 6500, 'on_track', 65, 3500],
      ['Food', 2000, 'over', 200, -1000],
      ['Fun', 4500, 'nearly', 90, 500],
    ]);
  });
  it('switches state at 80 and above 100 percent', () => {
    expect(budgetStatus(7999, 10000).state).toBe('on_track');
    expect(budgetStatus(8000, 10000).state).toBe('nearly');
    expect(budgetStatus(10000, 10000).state).toBe('nearly');
    expect(budgetStatus(10001, 10000).state).toBe('over');
    expect(budgetStatus(0, 10000)).toEqual({ state: 'on_track', percent: 0, left: 10000 });
  });
  it('waits for its category before it is sent', () => {
    const { categories, budgets } = build();
    categories.add(personal, 'Fun', 'c1');
    budgets.set(personal, categories.inSpace(personal)[0].id, '5', 'b1');
    expect(budgets.next()).toBeNull();
  });
});
