import { describe, expect, it } from 'vitest';

import { paidBy } from './money';

describe('who paid what', () => {
  it('sums each person, the most first, and skips unknown payers', () => {
    const rows = [
      { amount: 500, payer: 1 },
      { amount: 1200, payer: 2 },
      { amount: 300, payer: 1 },
      { amount: 999, payer: 7 },
      { amount: 100, payer: null },
    ];
    expect(paidBy(rows, [1, 2, 3])).toEqual([
      { user: 2, cents: 1200 },
      { user: 1, cents: 800 },
      { user: 3, cents: 0 },
    ]);
  });
});
