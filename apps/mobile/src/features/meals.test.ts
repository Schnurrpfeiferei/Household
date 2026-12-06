import { describe, expect, it } from 'vitest';

import { personal, type Space } from '../offline/collection';

const household = (id: number): Space => ({ kind: 'household', id });
import { MealPlans, Meals, addRange, dayCalories, inRange, rangeOf, weekDays, weekStart } from './meals';
import { Recipes } from './recipes';

const setup = () => {
  const plans = new MealPlans();
  const recipes = new Recipes();
  const meals = new Meals(plans, recipes);
  return { plans, recipes, meals };
};
const withRecipe = (recipes: Recipes, title: string, calories: number | null, space = personal, key = title) => {
  recipes.add(space, { title, tags: [], ingredient_groups: [], step_groups: [], nutrition: calories === null ? null : { calories } } as never, key, 1);
  return recipes.entries().find((e) => e.data.title === title)!;
};

describe('meal prep', () => {
  const prep = () => {
    const { plans, recipes, meals } = setup();
    plans.add(personal, 'Week', 'p1');
    const plan = plans.inSpace(personal)[0].id;
    const soup = rowIdOf(withRecipe(recipes, 'Soup', 300));
    const bread = rowIdOf(withRecipe(recipes, 'Bread', 200));
    meals.add(personal, plan, '2026-12-07', 'midday', soup, 1, 'cook');
    const cook = meals.rows(plan, false)[0].id;
    return { plan, soup, bread, meals, cook };
  };
  it('plans leftovers after the cooking meal and counts the batch', () => {
    const { plan, meals, cook } = prep();
    expect(meals.addLeftover(cook, '2026-12-07', 'midday', 1, 'a')).toBe('prep');
    expect(meals.addLeftover(cook, '2026-12-06', 'midday', 1, 'a')).toBe('prep');
    expect(meals.addLeftover(cook, '2026-12-07', 'afternoon', 1, 'a')).toBeNull();
    expect(meals.addLeftover(cook, '2026-12-08', 'midday', 1, 'b')).toBeNull();
    expect(meals.addLeftover(cook, '2026-12-09', 'midday', 1, 'c')).toBeNull();
    const rows = meals.rows(plan, false);
    expect(rows.find((r) => r.id === cook)).toMatchObject({ leftoverServings: 3, leftoverOf: null });
    expect(rows.filter((r) => r.leftoverOf === cook)).toHaveLength(3);
    // Only the cooking meal is counted on a shopping range.
    expect(inRange(rows, { from: '2026-12-07', to: '2026-12-09' })).toHaveLength(1);
  });
  it('does not stack leftovers on a leftover', () => {
    const { plan, meals, cook } = prep();
    meals.addLeftover(cook, '2026-12-08', 'midday', 1, 'a');
    const left = meals.rows(plan, false).find((r) => r.leftoverOf)!;
    expect(meals.addLeftover(left.id, '2026-12-09', 'midday', 1, 'b')).toBe('prep');
  });
  it('locks the recipe and the order of a meal in a prep', () => {
    const { plan, bread, soup, meals, cook } = prep();
    meals.addLeftover(cook, '2026-12-08', 'midday', 1, 'a');
    const left = meals.rows(plan, false).find((r) => r.leftoverOf)!;
    const edit = (row: string, day: string, slot: string, recipeRow: string) => meals.edit(meals.target(row)!, { day, slot, recipeRow, servings: 1 });
    expect(edit(cook, '2026-12-07', 'midday', bread)).toBe('prep');
    expect(edit(cook, '2026-12-08', 'midday', soup)).toBe('prep');
    expect(edit(cook, '2026-12-06', 'midday', soup)).toBeNull();
    expect(edit(left.id, '2026-12-06', 'midday', soup)).toBe('prep');
    expect(edit(left.id, '2026-12-08', 'midday', bread)).toBe('prep');
    expect(edit(left.id, '2026-12-10', 'midday', soup)).toBeNull();
    expect(meals.rows(plan, false).find((r) => r.id === left.id)!.leftoverOf).toBe(cook);
  });
  it('turns leftovers into normal meals when the prep ends or the cooking meal goes', () => {
    const { plan, meals, cook } = prep();
    meals.addLeftover(cook, '2026-12-08', 'midday', 2, 'a');
    meals.endPrep(cook);
    let rows = meals.rows(plan, false);
    expect(rows).toHaveLength(2);
    expect(rows.every((r) => r.leftoverOf === null && r.leftoverServings === 0)).toBe(true);
    // The same when the cooking meal is removed.
    meals.addLeftover(cook, '2026-12-09', 'midday', 1, 'b');
    meals.remove(meals.target(cook)!);
    rows = meals.rows(plan, false);
    expect(rows.map((r) => r.leftoverOf)).toEqual([null, null]);
  });
});

describe('weeks', () => {
  it('start on Monday', () => {
    expect(weekStart('2026-12-09')).toBe('2026-12-07');
    expect(weekStart('2026-12-07')).toBe('2026-12-07');
    expect(weekStart('2026-12-13')).toBe('2026-12-07');
    expect(weekDays('2026-12-07')).toHaveLength(7);
    expect(weekDays('2026-12-28')[6]).toBe('2027-01-03');
  });
});

describe('meals', () => {
  it('puts a recipe in a slot, and swaps and removes it', () => {
    const { plans, recipes, meals } = setup();
    plans.add(personal, 'Week', 'p1');
    const plan = plans.inSpace(personal)[0].id;
    const soup = withRecipe(recipes, 'Soup', 300);
    const bread = withRecipe(recipes, 'Bread', 200);
    expect(meals.add(personal, plan, '2026-12-07', 'midday', rowIdOf(soup), 4, 'm1')).toBeNull();
    const row = meals.rows(plan, false)[0];
    expect(row).toMatchObject({ title: 'Soup', servings: 4, slot: 'midday', calories: 300 });
    expect(meals.edit(meals.target(row.id)!, { day: '2026-12-07', slot: 'midday', recipeRow: rowIdOf(bread), servings: 2 })).toBeNull();
    expect(meals.rows(plan, false)[0]).toMatchObject({ title: 'Bread', servings: 2 });
    meals.remove(meals.target(row.id)!);
    expect(meals.rows(plan, false)).toEqual([]);
  });
  it('refuses a bad day, slot or servings and queues nothing', () => {
    const { plans, recipes, meals } = setup();
    plans.add(personal, 'Week', 'p1');
    const plan = plans.inSpace(personal)[0].id;
    const r = rowIdOf(withRecipe(recipes, 'Soup', 1));
    const before = meals.queued;
    expect(meals.add(personal, plan, '2026-02-30', 'midday', r, 2, 'a')).toBe('day');
    expect(meals.add(personal, plan, '2026-12-07', 'snack', r, 2, 'a')).toBe('slot');
    expect(meals.add(personal, plan, '2026-12-07', 'midday', r, 0, 'a')).toBe('servings');
    expect(meals.queued).toBe(before);
  });
  it('only offers the recipes of the plan’s own space', () => {
    const { plans, recipes, meals } = setup();
    const home = household(5);
    plans.add(home, 'Family', 'p1');
    const plan = plans.inSpace(home)[0].id;
    const mine = withRecipe(recipes, 'Mine', 1, personal);
    const ours = withRecipe(recipes, 'Ours', 1, home);
    expect(meals.recipesFor(home).map((r) => r.title)).toEqual(['Ours']);
    expect(meals.add(home, plan, '2026-12-07', 'midday', rowIdOf(mine), 2, 'a')).toBe('recipe');
    expect(meals.add(home, plan, '2026-12-07', 'midday', rowIdOf(ours), 2, 'b')).toBeNull();
  });
  it('empties the slots of a deleted recipe', () => {
    const { plans, recipes, meals } = setup();
    plans.add(personal, 'Week', 'p1');
    const plan = plans.inSpace(personal)[0].id;
    const soup = withRecipe(recipes, 'Soup', 1);
    meals.add(personal, plan, '2026-12-07', 'midday', rowIdOf(soup), 2, 'm1');
    expect(meals.rows(plan, false)).toHaveLength(1);
    recipes.remove(soup.target);
    expect(meals.rows(plan, false)).toEqual([]);
  });
  it('waits for a plan and recipe made on this device', () => {
    const { plans, recipes, meals } = setup();
    plans.add(personal, 'Week', 'plan-key');
    const plan = plans.inSpace(personal)[0].id;
    const soup = withRecipe(recipes, 'Soup', 1, personal, 'recipe-key');
    meals.add(personal, plan, '2026-12-07', 'midday', rowIdOf(soup), 2, 'm1');
    expect(meals.next()).toBeNull();
    plans.sent({ id: 4, space: personal, name: 'Week', version: 1 });
    expect(meals.next()).toBeNull();
    recipes.sent({ id: 9, space: personal, title: 'Soup', version: 1 } as never);
    const request = meals.request(meals.next()!);
    expect(request.body).toMatchObject({ plan: 4, recipe: 9, key: 'm1', servings: 2 });
  });
});

describe('calories', () => {
  const row = (calories: number | null) => ({ calories }) as never;
  it('adds a serving of each recipe and marks a recipe without a value', () => {
    expect(dayCalories([])).toBeNull();
    expect(dayCalories([row(300), row(500)])).toEqual({ kcal: 800, incomplete: false });
    expect(dayCalories([row(300), row(null)])).toEqual({ kcal: 300, incomplete: true });
    expect(dayCalories([row(null)])).toEqual({ kcal: 0, incomplete: true });
  });
});

describe('ranges', () => {
  const rows = [{ day: '2026-12-08' }, { day: '2026-12-10' }, { day: '2026-12-20' }] as never[];
  it('are the next days, the week, the plan or a custom one', () => {
    expect(rangeOf('next2', '2026-12-09', '2026-12-07', rows)).toEqual({ from: '2026-12-09', to: '2026-12-10' });
    expect(rangeOf('next3', '2026-12-09', '2026-12-07', rows)).toEqual({ from: '2026-12-09', to: '2026-12-11' });
    expect(rangeOf('week', '2026-12-09', '2026-12-07', rows)).toEqual({ from: '2026-12-07', to: '2026-12-13' });
    expect(rangeOf('plan', '2026-12-09', '2026-12-07', rows)).toEqual({ from: '2026-12-08', to: '2026-12-20' });
    expect(rangeOf('plan', '2026-12-09', '2026-12-07', [])).toBeNull();
    expect(rangeOf('custom', '2026-12-09', '2026-12-07', rows, { from: '2026-12-10', to: '2026-12-09' })).toBeNull();
    expect(rangeOf('custom', '2026-12-09', '2026-12-07', rows, { from: 'x', to: '2026-12-09' })).toBeNull();
  });
  it('show their meals before adding', () => {
    expect(inRange(rows, { from: '2026-12-08', to: '2026-12-10' })).toHaveLength(2);
  });
  it('are never added empty, offline, or before the server knows the plan', async () => {
    const ok = async () => ({ added: 1, merged: 2, skipped: ['Salt'] });
    const range = { from: '2026-12-08', to: '2026-12-09' };
    const base = { plan: 1, list: 2, range, meals: 2, offline: false, language: 'en' };
    expect(await addRange({ ...base, meals: 0 }, ok)).toBe('empty');
    expect(await addRange({ ...base, range: null }, ok)).toBe('empty');
    expect(await addRange({ ...base, offline: true }, ok)).toBe('offline');
    expect(await addRange({ ...base, plan: null }, ok)).toBe('waiting');
    expect(await addRange(base, ok)).toEqual({ added: 1, merged: 2, skipped: ['Salt'] });
    expect(await addRange(base, async () => Promise.reject(new Error('x')))).toBe('failed');
  });
});

function rowIdOf(entry: { target: { server: number } | { local: string } }): string {
  return 'server' in entry.target ? `s${entry.target.server}` : `l${entry.target.local}`;
}
