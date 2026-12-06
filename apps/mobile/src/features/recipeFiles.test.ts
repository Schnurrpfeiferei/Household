import { describe, expect, it } from 'vitest';

import { personal } from '../offline/collection';
import { Recipes, tidy, type RecipeFields } from './recipes';
import { exportFile, fitTag, fitUnit, parseDuration, parseFile, parseIngredientLine, plan, toMarkdown, toSchema } from './recipeFiles';

const pizza: RecipeFields = {
  title: 'Pizza',
  description: 'Crisp.',
  servings: 4,
  prep_minutes: 20,
  cook_minutes: 90,
  ingredient_groups: [
    { name: 'Dough', ingredients: [{ name: 'Flour', amount: 500, unit: 'g', note: null }, { name: 'Salt', amount: null, unit: null, note: 'a little' }] },
    { name: 'Topping', ingredients: [{ name: 'Cheese', amount: 0.5, unit: 'cup', note: null }] },
  ],
  step_groups: [{ name: 'Dough', steps: ['Knead'] }, { name: 'Bake', steps: ['Bake 30 minutes'] }],
  tags: ['italian', 'main', 'midday'],
  nutrition: { calories: 800, protein: null, carbs: null, fat: null, fiber: null, sugar: null },
  source: 'Grandma',
};

const empty = (): Recipes => new Recipes();
const added = (list: RecipeFields[]) => {
  const r = empty();
  list.forEach((f, i) => r.add(personal, f, `k${i}`, i));
  return r.entries().map((e) => e.data);
};

describe('JSON backup', () => {
  it('restores the same content, sections included, into an empty account', () => {
    const file = exportFile([pizza], 'json');
    expect(file.name).toBe('pizza.json');
    const parsed = parseFile(file.text);
    expect('recipes' in parsed).toBe(true);
    if (!('recipes' in parsed)) return;
    const result = plan(parsed.recipes, []);
    expect(result).toMatchObject({ duplicates: 0, invalid: 0 });
    const expected = tidy(pizza);
    expect(result.add).toEqual([('fields' in expected ? expected.fields : null)]);
    expect(result.add[0].ingredient_groups.map((g) => g.name)).toEqual(['Dough', 'Topping']);
  });

  it('adds nothing the second time', () => {
    const parsed = parseFile(exportFile([pizza], 'json').text);
    if (!('recipes' in parsed)) throw new Error('unreadable');
    const first = plan(parsed.recipes, []);
    const second = plan(parsed.recipes, first.add);
    expect(second.add).toEqual([]);
    expect(second.duplicates).toBe(1);
    // The same recipe twice in one file is added once.
    expect(plan([...parsed.recipes, ...parsed.recipes], []).add).toHaveLength(1);
    // Case, spaces and ingredient order do not make a recipe new.
    expect(plan(parsed.recipes, added([{ ...pizza, title: ' PIZZA ' }])).duplicates).toBe(1);
  });

  it('gives a clear error for a broken file and imports nothing', () => {
    expect(parseFile('not json {')).toEqual({ error: 'unreadable' });
    expect(parseFile('{"hello": 1}')).toEqual({ error: 'unknown-format' });
    expect(parseFile('[1, 2]')).toEqual({ error: 'unknown-format' });
    expect(parseFile('{"format": "household-recipes", "recipes": []}')).toEqual({ error: 'empty' });
    expect(parseFile('{"format": "household-recipes", "recipes": "x"}')).toEqual({ error: 'unknown-format' });
  });

  it('moves an unknown unit into the note and drops unknown tags', () => {
    const text = JSON.stringify({
      format: 'household-recipes',
      recipes: [{ title: 'X', ingredient_groups: [{ ingredients: [{ name: 'Rice', amount: 2, unit: 'handfuls', note: 'rinsed' }, { name: 'Oil', amount: 1, unit: 'EL' }] }], tags: ['Vegan', 'Lunch', 'tasty', 'Mittagessen'] }],
    });
    const parsed = parseFile(text);
    if (!('recipes' in parsed)) throw new Error('unreadable');
    const [rice, oil] = parsed.recipes[0]!.ingredient_groups[0].ingredients;
    expect(rice).toMatchObject({ unit: null, note: 'rinsed, handfuls', amount: 2 });
    expect(oil).toMatchObject({ unit: 'tbsp' });
    expect(parsed.recipes[0]!.tags).toEqual(['vegan', 'midday']);
  });

  it('reports a recipe without a title as invalid and imports the others', () => {
    const parsed = parseFile(JSON.stringify({ format: 'household-recipes', recipes: [{ title: ' ' }, { title: 'Soup' }] }));
    if (!('recipes' in parsed)) throw new Error('unreadable');
    const result = plan(parsed.recipes, []);
    expect(result.add.map((r) => r.title)).toEqual(['Soup']);
    expect(result.invalid).toBe(1);
  });
});

describe('schema.org', () => {
  it('exports a Recipe that reads back to the same content', () => {
    const schema = JSON.parse(toSchema([pizza]));
    expect(schema['@type']).toBe('Recipe');
    expect(schema.prepTime).toBe('PT20M');
    expect(schema.cookTime).toBe('PT1H30M');
    expect(schema.recipeIngredient[0]).toBe('500 g Flour');
    const back = parseFile(toSchema([pizza]));
    if (!('recipes' in back)) throw new Error('unreadable');
    const r = back.recipes[0]!;
    expect(r).toMatchObject({ title: 'Pizza', servings: 4, prep_minutes: 20, cook_minutes: 90 });
    expect(r.step_groups.map((g) => g.name)).toEqual(['Dough', 'Bake']);
    expect(r.ingredient_groups[0].ingredients[0]).toMatchObject({ name: 'Flour', amount: 500, unit: 'g' });
  });

  it('reads a page-style Recipe in a graph, with text steps and fitted units', () => {
    const page = JSON.stringify({
      '@context': 'https://schema.org',
      '@graph': [
        { '@type': 'WebSite' },
        {
          '@type': ['Recipe'],
          name: 'Pancakes',
          recipeYield: ['4 servings', '4'],
          prepTime: 'PT10M',
          recipeIngredient: ['2 cups flour', '1 1/2 tsp baking powder', 'a pinch of salt', '3 eggs', '250 ml milk'],
          recipeInstructions: 'Mix.\nFry.',
          recipeCategory: 'Breakfast',
          keywords: 'vegetarian, tasty',
        },
      ],
    });
    const parsed = parseFile(page);
    if (!('recipes' in parsed)) throw new Error('unreadable');
    const r = parsed.recipes[0]!;
    expect(r.servings).toBe(4);
    expect(r.ingredient_groups[0].ingredients).toEqual([
      { name: 'flour', amount: 2, unit: 'cup' },
      { name: 'baking powder', amount: 1.5, unit: 'tsp' },
      { name: 'a pinch of salt' },
      { name: 'eggs', amount: 3, unit: null },
      { name: 'milk', amount: 250, unit: 'ml' },
    ]);
    expect(r.step_groups).toEqual([{ name: null, steps: ['Mix.', 'Fry.'] }]);
    expect(r.tags).toEqual(['vegetarian', 'breakfast']);
  });
});

describe('spellings and Markdown', () => {
  it('fits units and tags written in any of the five languages', () => {
    expect(fitUnit('Gramm')).toBe('g');
    expect(fitUnit('Teaspoons')).toBe('tsp');
    expect(fitUnit('cucchiaio')).toBe('tbsp');
    expect(fitUnit('handful')).toBeNull();
    expect(fitTag('Gluten-free')).toBe('gluten_free');
    expect(fitTag('Végétarien')).toBe('vegetarian');
    expect(fitTag('Nope')).toBeNull();
    expect(parseDuration('PT1H30M')).toBe(90);
    expect(parseDuration('P1DT2H')).toBe(1560);
    expect(parseDuration('soon')).toBeNull();
    expect(parseIngredientLine('1/2 cup sugar')).toEqual({ name: 'sugar', amount: 0.5, unit: 'cup' });
  });

  it('writes Markdown with sections and continuing step numbers', () => {
    const md = toMarkdown([pizza]);
    expect(md).toContain('# Pizza');
    expect(md).toContain('### Dough');
    expect(md).toContain('- 500 g Flour');
    expect(md).toContain('1. Knead');
    expect(md).toContain('2. Bake 30 minutes');
  });
});
