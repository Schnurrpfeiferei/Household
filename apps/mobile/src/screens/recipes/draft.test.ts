import { describe, expect, it } from 'vitest';

import { blank, keptFor, readKept, toDraft, toFields } from './draft';

describe('recipe drafts', () => {
  it('turns a draft into fields and back', () => {
    const draft = { ...blank, title: 'Soup', servings: '4', ingredients: [{ name: null, rows: [{ name: 'Leek', amount: '2', unit: '', note: '' }] }] };
    const fields = toFields(draft);
    expect(typeof fields).not.toBe('string');
    if (typeof fields === 'string') return;
    expect(fields.servings).toBe(4);
    expect(toDraft(null, fields).ingredients[0].rows[0]).toEqual({ name: 'Leek', amount: '2', unit: '', note: '' });
  });

  it('refuses a word where a number belongs', () => {
    expect(toFields({ ...blank, servings: 'four' })).toBe('number');
  });

  it('reads a kept draft and ignores broken ones', () => {
    const kept = { draft: { ...blank, title: 'Pie' }, step: 2 };
    expect(readKept(JSON.stringify(kept))).toEqual(kept);
    expect(readKept('{')).toBeNull();
    expect(readKept(JSON.stringify({ draft: { title: 3 } }))).toBeNull();
    expect(readKept(JSON.stringify({ draft: kept.draft, step: 9 }))?.step).toBe(0);
    expect(readKept(null)).toBeNull();
  });

  it('keeps a draft only for the recipe it belongs to', () => {
    const kept = { draft: { ...blank, row: 'r1' }, step: 0 };
    expect(keptFor(kept, 'r1')).toBe(kept);
    expect(keptFor(kept, null)).toBeNull();
  });
});
