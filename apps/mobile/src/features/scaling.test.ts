import { describe, expect, it } from 'vitest';

import { convert, defaultSystem, scale, show, showGroups, unitsFor } from './scaling';

describe('servings', () => {
  it('multiplies every amount by 1.5 from 4 to 6 servings, and keeps an empty one empty', () => {
    expect(scale(2, 4, 6)).toBe(3);
    expect(scale(0.5, 4, 6)).toBe(0.75);
    expect(scale(null, 4, 6)).toBeNull();
    expect(scale(undefined, 4, 6)).toBeNull();
    expect(scale(2, 0, 6)).toBeNull();
    expect(show({ name: 'Salt' }, 4, 6, 'metric')).toEqual({ amount: '', unit: null, name: 'Salt', note: null });
    expect(show({ name: 'Eggs', amount: 2, unit: 'piece' }, 4, 6, 'metric').amount).toBe('3');
  });

  it('does not change the saved recipe', () => {
    const recipe = { title: 'x', servings: 4, ingredient_groups: [{ ingredients: [{ name: 'Flour', amount: 500, unit: 'g' }] }], step_groups: [], tags: [] };
    const copy = JSON.parse(JSON.stringify(recipe));
    expect(showGroups(recipe, 6, 'metric')[0].ingredients[0].amount).toBe('750');
    expect(recipe).toEqual(copy);
  });

  it('shows the saved amounts when the recipe has no servings to scale from', () => {
    expect(show({ name: 'Flour', amount: 500, unit: 'g' }, null, 6, 'metric').amount).toBe('500');
  });
});

describe('unit systems', () => {
  it('converts mass and volume to the chosen system', () => {
    expect(convert(1, 'lb', 'metric')).toEqual({ amount: 454, unit: 'g' });
    expect(convert(3, 'lb', 'metric')).toEqual({ amount: 1.36, unit: 'kg' });
    expect(convert(8, 'oz', 'metric')).toEqual({ amount: 227, unit: 'g' });
    expect(convert(1, 'cup', 'metric')).toEqual({ amount: 237, unit: 'ml' });
    expect(convert(500, 'g', 'imperial')).toEqual({ amount: 1.1, unit: 'lb' });
    expect(convert(200, 'g', 'imperial')).toEqual({ amount: 7.05, unit: 'oz' });
    expect(convert(2, 'kg', 'imperial')).toEqual({ amount: 4.41, unit: 'lb' });
    expect(convert(250, 'ml', 'imperial')).toEqual({ amount: 1.06, unit: 'cup' });
    expect(convert(30, 'ml', 'imperial')).toEqual({ amount: 1.01, unit: 'fl_oz' });
  });

  it('keeps spoons, counts and units already in the system', () => {
    for (const unit of ['tsp', 'tbsp', 'piece', 'pinch', 'clove', 'can']) {
      expect(convert(2, unit, 'imperial')).toEqual({ amount: 2, unit });
      expect(convert(2, unit, 'metric')).toEqual({ amount: 2, unit });
    }
    expect(convert(1500, 'g', 'metric')).toEqual({ amount: 1500, unit: 'g' });
    expect(convert(3, 'cup', 'imperial')).toEqual({ amount: 3, unit: 'cup' });
  });

  it('never turns cups into grams or grams into cups', () => {
    for (const system of ['metric', 'imperial'] as const) {
      expect(['ml', 'l', 'fl_oz', 'cup']).toContain(convert(1, 'cup', system).unit);
      expect(['g', 'kg', 'oz', 'lb']).toContain(convert(100, 'g', system).unit);
    }
  });

  it('offers the units of the system and keeps a saved foreign unit visible', () => {
    expect(unitsFor('metric', 'g')).toEqual(['g', 'kg', 'ml', 'l', 'tsp', 'tbsp', 'piece', 'pinch', 'clove', 'slice', 'can', 'pack', 'bunch']);
    expect(unitsFor('metric', 'cup')[0]).toBe('cup');
    expect(unitsFor('imperial', 'cup')).not.toContain('g');
    expect(unitsFor('imperial', 'cup')[0]).toBe('oz');
  });

  it('defaults to imperial only where cups and ounces are used', () => {
    expect(defaultSystem('en-US')).toBe('imperial');
    expect(defaultSystem('de-DE')).toBe('metric');
    expect(defaultSystem('en-GB')).toBe('metric');
    expect(defaultSystem('en')).toBe('metric');
  });
});
