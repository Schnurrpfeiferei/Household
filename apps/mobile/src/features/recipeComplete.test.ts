import { describe, expect, it } from 'vitest';

import { isEmpty, messageProblem, withAddition } from './recipeComplete';
import type { RecipeFields } from './recipes';

const recipe = (): RecipeFields => ({
  title: 'Pizza',
  servings: 4,
  ingredient_groups: [
    { name: 'Topping', ingredients: [{ name: 'Tomatoes' }] },
    { name: null, ingredients: [{ name: 'Salt', amount: 1, unit: 'tsp' }] },
  ],
  step_groups: [{ name: null, steps: ['Bake.'] }],
  tags: [],
});

describe('withAddition', () => {
  it('leaves every existing row where it was', () => {
    const before = recipe();
    const snapshot = JSON.parse(JSON.stringify(before));
    const after = withAddition(before, {
      ingredient_groups: [
        { name: 'topping', ingredients: [{ name: ' tomatoes' }, { name: 'Basil' }] },
        { name: 'Dough', ingredients: [{ name: 'Flour', amount: 500, unit: 'g' }, { name: 'flour' }] },
        { name: null, ingredients: [{ name: 'Oil' }, { name: 'SALT' }] },
      ],
      step_groups: [
        { name: 'Dough', steps: ['Knead.'] },
        { name: null, steps: ['bake.', 'Serve.'] },
      ],
    });
    // The recipe passed in is not changed, and the old rows are identical.
    expect(before).toEqual(snapshot);
    expect(after.servings).toBe(4);
    expect(after.ingredient_groups[0].ingredients[0]).toEqual({ name: 'Tomatoes' });
    expect(after.ingredient_groups[1].ingredients[0]).toEqual({ name: 'Salt', amount: 1, unit: 'tsp' });
    expect(after.ingredient_groups[0].ingredients.map((i) => i.name)).toEqual(['Tomatoes', 'Basil']);
    expect(after.ingredient_groups[1].ingredients.map((i) => i.name)).toEqual(['Salt', 'Oil']);
    expect(after.ingredient_groups[2]).toEqual({ name: 'Dough', ingredients: [{ name: 'Flour', amount: 500, unit: 'g' }] });
    expect(after.step_groups[0].steps).toEqual(['Bake.', 'Serve.']);
    expect(after.step_groups[1]).toEqual({ name: 'Dough', steps: ['Knead.'] });
  });
  it('does not take the same name in another section as a duplicate', () => {
    const after = withAddition(recipe(), { ingredient_groups: [{ name: 'Dough', ingredients: [{ name: 'Salt' }] }], step_groups: [] });
    expect(after.ingredient_groups[2].ingredients).toEqual([{ name: 'Salt' }]);
  });
});

describe('the message and an empty answer', () => {
  it('limits the message to 1000 characters', () => {
    expect(messageProblem('  ')).toBe('empty');
    expect(messageProblem('ä'.repeat(1000))).toBeNull();
    expect(messageProblem('ä'.repeat(1001))).toBe('long');
  });
  it('knows an answer with nothing to add', () => {
    expect(isEmpty({ ingredient_groups: [], step_groups: [] })).toBe(true);
    expect(isEmpty({ ingredient_groups: [{ name: null, ingredients: [] }], step_groups: [{ name: null, steps: ['x'] }] })).toBe(false);
  });
});
