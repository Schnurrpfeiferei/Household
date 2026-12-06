import { describe, expect, it } from 'vitest';

import { personal } from '../offline/collection';
import {
  Recipes,
  addGroup,
  formatAmount,
  moveGroup,
  parseAmount,
  removeGroup,
  renameGroup,
  stepStarts,
  tidy,
  type IngredientGroup,
  type RecipeFilter,
  type RecipeFields,
} from './recipes';

const base = (over: Partial<RecipeFields> = {}): RecipeFields => ({
  title: 'Soup',
  ingredient_groups: [{ name: null, ingredients: [{ name: 'Water', amount: 1, unit: 'l' }] }],
  step_groups: [{ name: null, steps: ['Boil'] }],
  tags: [],
  ...over,
});

describe('amounts', () => {
  it('accepts 2, 1.5 and 1/2, keeps empty empty, and refuses other text', () => {
    expect(parseAmount('2')).toEqual({ amount: 2 });
    expect(parseAmount('1.5')).toEqual({ amount: 1.5 });
    expect(parseAmount('1/2')).toEqual({ amount: 0.5 });
    expect(parseAmount('  ')).toEqual({ amount: null });
    for (const bad of ['abc', '1,5', '1/0', '0', '-1', '1 1/2', '2x']) expect(parseAmount(bad), bad).toEqual({ invalid: true });
    expect(formatAmount(1 / 3)).toBe('0.33');
    expect(formatAmount(2)).toBe('2');
  });
});

describe('what the server refuses', () => {
  it('refuses an unlisted unit or tag, a second meal tag and a bad number', () => {
    const unit = base({ ingredient_groups: [{ ingredients: [{ name: 'x', unit: 'handful' }] }] });
    expect(tidy(unit)).toEqual({ refusal: 'unit' });
    expect(tidy(base({ tags: ['tasty'] }))).toEqual({ refusal: 'tag' });
    expect(tidy(base({ tags: ['breakfast', 'snack'] }))).toEqual({ refusal: 'tag' });
    expect(tidy(base({ tags: ['vegan', 'main', 'midday'] }))).toHaveProperty('fields');
    expect(tidy(base({ servings: 0 }))).toEqual({ refusal: 'number' });
    expect(tidy(base({ title: ' ' }))).toEqual({ refusal: 'title' });
    expect(tidy(base({ ingredient_groups: [{ ingredients: [{ name: 'x', amount: 0 }] }] }))).toEqual({ refusal: 'amount' });
  });

  it('trims, drops empty rows and keeps an unknown amount empty', () => {
    const result = tidy(
      base({ title: ' Soup ', ingredient_groups: [{ name: ' Base ', ingredients: [{ name: ' Salt ' }, { name: ' ' }] }], step_groups: [{ steps: [' a ', ''] }] }),
    );
    expect(result).toHaveProperty('fields');
    if ('fields' in result) {
      expect(result.fields.title).toBe('Soup');
      expect(result.fields.ingredient_groups).toEqual([{ name: 'Base', ingredients: [{ name: 'Salt', amount: null, unit: null, note: null }] }]);
      expect(result.fields.step_groups[0].steps).toEqual(['a']);
    }
  });
});

describe('sections', () => {
  const groups: IngredientGroup[] = [
    { name: 'Dough', ingredients: [{ name: 'Flour' }] },
    { name: 'Topping', ingredients: [{ name: 'Cheese' }, { name: 'Ham' }] },
  ];

  it('adds, renames and reorders without losing rows', () => {
    const added = addGroup(groups, { name: 'Sauce', ingredients: [] });
    expect(added.map((g) => g.name)).toEqual(['Dough', 'Topping', 'Sauce']);
    expect(renameGroup(added, 2, 'Glaze')[2].name).toBe('Glaze');
    const moved = moveGroup(added, 1, -1);
    expect(moved.map((g) => g.name)).toEqual(['Topping', 'Dough', 'Sauce']);
    expect(moved[0].ingredients).toHaveLength(2);
    expect(moveGroup(added, 0, -1)).toBe(added);
  });

  it('keeps the rows of a removed section', () => {
    const last = removeGroup(groups, 1);
    expect(last).toHaveLength(1);
    expect(last[0].ingredients.map((i) => i.name)).toEqual(['Flour', 'Cheese', 'Ham']);
    const first = removeGroup(groups, 0);
    expect(first[0].name).toBe('Topping');
    expect(first[0].ingredients.map((i) => i.name)).toEqual(['Flour', 'Cheese', 'Ham']);
    expect(removeGroup([groups[0]], 0)[0]).toEqual({ name: null, ingredients: [{ name: 'Flour' }] });
  });

  it('continues step numbers across sections', () => {
    expect(stepStarts([{ steps: ['a', 'b'] }, { name: 'Bake', steps: ['c'] }, { name: 'Serve', steps: ['d', 'e'] }])).toEqual([1, 3, 4]);
    expect(stepStarts([{ steps: ['a'] }])).toEqual([1]);
  });
});

describe('the list', () => {
  const recipes = () => {
    const r = new Recipes();
    r.add(personal, base({ title: 'Pancakes', tags: ['breakfast', 'vegetarian'], prep_minutes: 10, cook_minutes: 10, ingredient_groups: [{ ingredients: [{ name: 'Milk' }] }] }), 'a', 1);
    r.add(personal, base({ title: 'Apple pie', tags: ['snack', 'vegetarian'], prep_minutes: 60, ingredient_groups: [{ ingredients: [{ name: 'Apples' }] }] }), 'b', 2);
    r.add(personal, base({ title: 'Stew', tags: ['midday'], ingredient_groups: [{ ingredients: [{ name: 'Beef' }] }] }), 'c', 3);
    return r;
  };
  const filter: RecipeFilter = { search: '', meal: null, tags: [], sort: 'newest' };
  const titles = (r: Recipes, f = filter) => r.rows(personal, f, false).rows.map((x) => x.recipe.title);

  it('sorts newest, A to Z and quickest, with unknown times last', () => {
    const r = recipes();
    expect(titles(r)).toEqual(['Stew', 'Apple pie', 'Pancakes']);
    expect(titles(r, { ...filter, sort: 'az' })).toEqual(['Apple pie', 'Pancakes', 'Stew']);
    expect(titles(r, { ...filter, sort: 'quickest' })).toEqual(['Pancakes', 'Apple pie', 'Stew']);
  });

  it('searches titles and ingredients, filters by tag and shows meal counts', () => {
    const r = recipes();
    expect(titles(r, { ...filter, search: 'apples' })).toEqual(['Apple pie']);
    expect(titles(r, { ...filter, search: 'PANC milk' })).toEqual(['Pancakes']);
    expect(titles(r, { ...filter, search: 'PANC beef' })).toEqual([]);
    expect(titles(r, { ...filter, tags: ['vegetarian'], sort: 'az' })).toEqual(['Apple pie', 'Pancakes']);
    const { counts } = r.rows(personal, { ...filter, tags: ['vegetarian'] }, false);
    expect(counts).toMatchObject({ all: 2, breakfast: 1, midday: 0, snack: 1 });
    expect(titles(r, { ...filter, meal: 'midday' })).toEqual(['Stew']);
  });

  it('queues a recipe made offline for the server, without the local time', () => {
    const r = recipes();
    const next = r.next();
    expect(next && 'create' in next).toBe(true);
    const body = r.request(r.next()!).body as Record<string, unknown>;
    expect(body).toMatchObject({ title: 'Pancakes' });
    expect(body).not.toHaveProperty('created');
  });
});
