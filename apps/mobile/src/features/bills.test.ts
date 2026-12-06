import { describe, expect, it } from 'vitest';

import { personal, type Space } from '../offline/collection';
import { Bills, SavingEntries, SavingGoals, dueBills, monthsLeft, nextDue, progress } from './bills';
import { ExpenseCategories, Expenses } from './money';

const household = (id: number): Space => ({ kind: 'household', id });
const setup = () => {
  const categories = new ExpenseCategories();
  const expenses = new Expenses(categories);
  return { categories, expenses, bills: new Bills(categories) };
};
const bill = (name = 'Rent', due = '2026-01-31', repeat = 'monthly', categoryRow: string | null = null, amount = '800') => ({ name, amount, due, repeat, categoryRow });
const pay = (key: string, day = '2026-01-30', payer: number | null = null) => ({ key, day, payer, split: null });

describe('due days', () => {
  it('keep to the end of the month', () => {
    expect(nextDue('2026-01-31', 31, 'monthly')).toBe('2026-02-28');
    expect(nextDue('2026-02-28', 31, 'monthly')).toBe('2026-03-31');
    expect(nextDue('2028-01-31', 31, 'monthly')).toBe('2028-02-29');
    expect(nextDue('2026-11-30', 30, 'quarterly')).toBe('2027-02-28');
    expect(nextDue('2028-02-29', 29, 'yearly')).toBe('2029-02-28');
    expect(nextDue('2029-02-28', 29, 'yearly')).toBe('2030-02-28');
    expect(nextDue('2026-12-31', 31, 'monthly')).toBe('2027-01-31');
    expect(nextDue('2026-12-28', 28, 'weekly')).toBe('2027-01-04');
    expect(nextDue('2026-12-28', 28, 'once')).toBeNull();
  });
});

describe('bills', () => {
  it('adds and edits, and refuses bad input without queueing', () => {
    const { bills } = setup();
    const before = bills.queued;
    expect(bills.add(personal, bill('  ', '2026-01-31'), 'a')).toBe('name');
    expect(bills.add(personal, bill('Rent', '2026-02-30'), 'a')).toBe('day');
    expect(bills.add(personal, bill('Rent', '2026-01-31', 'monthly', null, 'x'), 'a')).toBe('amount');
    expect(bills.add(personal, bill('Rent', '2026-01-31', 'daily'), 'a')).not.toBeNull();
    expect(bills.queued).toBe(before);
    expect(bills.add(personal, bill(' Rent  '), 'b1')).toBeNull();
    const [row] = bills.rows(personal, false);
    expect(row).toMatchObject({ name: 'Rent', amount: 80000, due: '2026-01-31', repeat: 'monthly' });
    expect(bills.edit(bills.target(row.id)!, bill('Rent', '2026-02-15', 'monthly', null, '850'))).toBeNull();
    expect(bills.rows(personal, false)[0]).toMatchObject({ due: '2026-02-15', amount: 85000 });
  });
  it('moves from 31 January to the end of February and then 31 March when paid', () => {
    const { bills, expenses } = setup();
    bills.add(personal, bill(), 'b1');
    const row = bills.rows(personal, false)[0].id;
    expect(bills.pay(row, pay('p1', '2026-01-30'), expenses)).toBeNull();
    expect(bills.rows(personal, false)[0].due).toBe('2026-02-28');
    expect(bills.pay(row, pay('p2', '2026-02-28'), expenses)).toBeNull();
    expect(bills.rows(personal, false)[0].due).toBe('2026-03-31');
    // Each payment is an expense of the bill, shown at once, under the key of the payment.
    expect(expenses.rows(personal, '2026-01', { category: null, search: '' }, false)[0]).toMatchObject({ amount: 80000, note: 'Rent' });
    expect(expenses.rows(personal, '2026-02', { category: null, search: '' }, false)).toHaveLength(1);
  });
  it('ends a bill that does not repeat once it is paid', () => {
    const { bills, expenses } = setup();
    bills.add(personal, bill('Fine', '2026-05-01', 'once', null, '30'), 'b1');
    bills.pay(bills.rows(personal, false)[0].id, pay('p1', '2026-05-01'), expenses);
    expect(bills.rows(personal, false)).toEqual([]);
    expect(expenses.rows(personal, '2026-05', { category: null, search: '' }, false)).toHaveLength(1);
  });
  it('sends the payment with its key, so a retry makes one expense', () => {
    const { bills, expenses } = setup();
    bills.add(household(1), bill(), 'b1');
    const row = bills.rows(household(1), false)[0].id;
    bills.pay(row, { key: 'k-1', day: '2026-01-30', payer: 7, split: { kind: 'equal' } }, expenses);
    const made = expenses.next();
    expect(made && 'create' in made && made.create).toMatchObject({ key: 'k-1', payer: 7, split: { kind: 'equal' } });
  });
  it('keeps the last payer and split to start the next payment from', () => {
    const { bills, expenses } = setup();
    bills.add(household(1), bill(), 'b1');
    const row = bills.rows(household(1), false)[0].id;
    bills.pay(row, { key: 'k-1', day: '2026-01-30', payer: 7, split: { kind: 'others' } }, expenses);
    expect(bills.rows(household(1), false)[0]).toMatchObject({ lastPayer: 7, lastSplit: { kind: 'others' } });
  });
  it('lists the overdue and today’s bills', () => {
    const { bills } = setup();
    bills.add(personal, bill('A', '2026-12-01'), 'a');
    bills.add(personal, bill('B', '2026-12-07'), 'b');
    bills.add(personal, bill('C', '2026-12-09'), 'c');
    const { overdue, today } = dueBills(bills.rows(null, false), '2026-12-07');
    expect(overdue.map((r) => r.name)).toEqual(['A']);
    expect(today.map((r) => r.name)).toEqual(['B']);
  });
  it('waits for its category before it is sent', () => {
    const { bills, categories } = setup();
    categories.add(personal, 'Home', 'c1');
    bills.add(personal, bill('Rent', '2026-01-31', 'monthly', categories.inSpace(personal)[0].id), 'b1');
    expect(bills.next()).toBeNull();
  });
});

describe('savings', () => {
  const build = () => {
    const goals = new SavingGoals();
    return { goals, entries: new SavingEntries(goals) };
  };
  it('adds goals and tidies them', () => {
    const { goals } = build();
    expect(goals.add(personal, { name: ' ', target: '100', date: '' }, 'g')).toBe('name');
    expect(goals.add(personal, { name: 'Holiday', target: '0', date: '' }, 'g')).toBe('amount');
    expect(goals.add(personal, { name: 'Holiday', target: '1000', date: '2027-02-30' }, 'g')).toBe('date');
    expect(goals.add(personal, { name: 'Holiday', target: '1.000,00', date: '2027-06-01' }, 'g1')).toBeNull();
    expect(goals.entries()[0].data).toMatchObject({ name: 'Holiday', target: 100000, date: '2027-06-01' });
  });
  it('keeps a history of deposits and withdrawals and never goes below nothing', () => {
    const { goals, entries } = build();
    goals.add(personal, { name: 'Holiday', target: '1000', date: '' }, 'g1');
    const goal = `l${'g1'}`;
    expect(entries.add(personal, goal, 1, '500', '2026-12-01', '', 'e1')).toBeNull();
    expect(entries.add(personal, goal, -1, '200', '2026-12-02', 'repair', 'e2')).toBeNull();
    expect(entries.saved(goal)).toBe(30000);
    expect(entries.add(personal, goal, -1, '300,01', '2026-12-03', '', 'e3')).toBe('amount');
    expect(entries.add(personal, goal, 1, '0', '2026-12-03', '', 'e4')).toBe('amount');
    expect(entries.add(personal, goal, 1, '5', '2026-02-30', '', 'e4')).toBe('day');
    expect(entries.rows(goal, false).map((r) => r.amount)).toEqual([-20000, 50000]);
    // The deposit cannot be removed while the withdrawal needs it; the withdrawal can.
    const [withdrawal, deposit] = entries.rows(goal, false);
    expect(entries.remove(deposit.id)).toBe(false);
    expect(entries.remove(withdrawal.id)).toBe(true);
    expect(entries.saved(goal)).toBe(50000);
  });
  it('waits for its goal before it is sent', () => {
    const { goals, entries } = build();
    goals.add(personal, { name: 'Holiday', target: '1000', date: '' }, 'g1');
    entries.add(personal, 'lg1', 1, '5', '2026-12-01', '', 'e1');
    expect(entries.next()).toBeNull();
  });
  it('works out the monthly amount, rounded up', () => {
    expect(monthsLeft('2026-12-07', '2027-06-07')).toBe(6);
    expect(monthsLeft('2026-12-07', '2027-06-06')).toBe(5);
    expect(monthsLeft('2026-12-07', '2026-12-20')).toBe(1);
    expect(monthsLeft('2026-12-07', '2025-01-01')).toBe(1);
    expect(progress(100000, 30000, '2027-06-07', '2026-12-07')).toEqual({ saved: 30000, percent: 30, left: 70000, monthly: 11667, reached: false });
    expect(progress(100000, 30000, null, '2026-12-07').monthly).toBeNull();
    expect(progress(100000, 100000, '2027-06-07', '2026-12-07')).toMatchObject({ percent: 100, left: 0, monthly: null, reached: true });
    expect(progress(100000, 150000, '2027-06-07', '2026-12-07').percent).toBe(100);
  });
});
