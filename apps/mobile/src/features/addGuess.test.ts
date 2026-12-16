import { describe, expect, it } from 'vitest';

import { expenseOf, guessKind, linkOf, shoppingOf } from './addGuess';

describe('guessKind', () => {
  it('uses the tab kind for an empty or plain line', () => {
    expect(guessKind('', 'shopping')).toBe('shopping');
    expect(guessKind('Call the plumber', 'task')).toBe('task');
  });

  it('reads expenses, shopping items, links and notes', () => {
    expect(guessKind('12.50 € pizza', 'task')).toBe('expense');
    expect(guessKind('pizza 12,50 eur', 'task')).toBe('expense');
    expect(guessKind('12.50 pizza', 'expense')).toBe('expense');
    expect(guessKind('2 milk', 'task')).toBe('shopping');
    expect(guessKind('1.5 flour', 'task')).toBe('shopping');
    expect(guessKind('1.5 flour', 'shopping')).toBe('shopping');
    expect(guessKind('oat milk', 'shopping')).toBe('shopping');
    expect(guessKind('https://example.com/dal', 'task')).toBe('recipe');
    expect(guessKind('a'.repeat(90), 'task')).toBe('note');
    expect(guessKind('first line\nsecond line', 'task')).toBe('note');
  });
});

describe('prices with cents', () => {
  it('reads them as an expense on every tab', () => {
    for (const tab of ['task', 'shopping', 'expense'] as const) {
      expect(guessKind('12.50 pizza', tab)).toBe('expense');
      expect(guessKind('pizza 12,50', tab)).toBe('expense');
    }
    expect(guessKind('2 milk', 'shopping')).toBe('shopping');
  });
});

describe('fields', () => {
  it('splits an expense into amount and note', () => {
    expect(expenseOf('12,50 pizza')).toEqual({ amount: '12.50', note: 'pizza' });
    expect(expenseOf('€ 8 cinema')).toEqual({ amount: '8', note: 'cinema' });
    expect(expenseOf('taxi 23.40 eur')).toEqual({ amount: '23.40', note: 'taxi' });
    expect(expenseOf('pizza')).toBeNull();
  });

  it('splits a shopping line into name and amount', () => {
    expect(shoppingOf('2 milk')).toEqual({ name: 'milk', amount: '2' });
    expect(shoppingOf('eggs 12')).toEqual({ name: 'eggs', amount: '12' });
    expect(shoppingOf('oat milk')).toEqual({ name: 'oat milk', amount: '' });
  });

  it('finds the link of a recipe line', () => {
    expect(linkOf('look https://example.com/dal')).toBe('https://example.com/dal');
    expect(linkOf('Grandma’s dal')).toBeNull();
  });
});
