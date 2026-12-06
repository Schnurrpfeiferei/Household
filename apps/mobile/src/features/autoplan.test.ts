import { describe, expect, it } from 'vitest';

import { autoPlan, planDays, slotKey, type Candidate, type Goals, type Skips } from './autoplan';
import type { MealRow } from './meals';
import { MealPlans, Meals } from './meals';
import { Recipes } from './recipes';
import { personal } from '../offline/collection';

const goals: Goals = { calories: null, diet: null, maxMinutes: null, weeks: 1, servings: 2, mode: 'keep' };
const none: Skips = { days: [], meals: [], servings: {} };
const START = '2026-12-07';
const recipe = (row: string, over: Partial<Candidate> = {}): Candidate => ({ row, title: row, tags: [], calories: 500, minutes: 20, ...over });
const meal = (id: string, day: string, slot: string, rec: string): MealRow => ({ id, day, slot, servings: 2, recipe: rec, title: rec, calories: null, waiting: false, leftoverOf: null, leftoverServings: 0 });

describe('auto planner', () => {
  it('gives the same plan for the same input', () => {
    const cs = [recipe('s1'), recipe('s2'), recipe('s3'), recipe('s4')];
    expect(autoPlan(cs, [], START, goals, none)).toEqual(autoPlan([...cs].reverse(), [], START, goals, none));
    expect(autoPlan(cs, [], START, goals, none).place).toHaveLength(21);
  });
  it('never plans a recipe twice on a day, and rotates the least used', () => {
    const cs = [recipe('s1'), recipe('s2'), recipe('s3')];
    const plan = autoPlan(cs, [], START, goals, none);
    for (const day of planDays(START, 1)) {
      const rs = plan.place.filter((p) => p.day === day).map((p) => p.recipe);
      expect(new Set(rs).size).toBe(rs.length);
    }
    const counts = cs.map((c) => plan.place.filter((p) => p.recipe === c.row).length);
    expect(Math.max(...counts) - Math.min(...counts)).toBeLessThanOrEqual(1);
  });
  it('leaves a slot empty when too few recipes remain for the day', () => {
    const plan = autoPlan([recipe('s1'), recipe('s2')], [], START, goals, none);
    expect(plan.place).toHaveLength(14);
    expect(plan.unfilled).toHaveLength(7);
    expect(plan.unfilled[0]).toMatchObject({ slot: 'afternoon', reason: 'no-fit' });
  });
  it('splits calories 30/40/30 and takes the closest recipe within 35 percent', () => {
    const cs = [recipe('s1', { calories: 600 }), recipe('s2', { calories: 800 }), recipe('s3', { calories: 1500 }), recipe('s4', { calories: 590 })];
    const plan = autoPlan(cs, [], START, { ...goals, calories: 2000 }, none);
    const first = plan.place.filter((p) => p.day === START);
    // breakfast 600 -> s1; midday 800 -> s2; afternoon 600 -> s4 (s1 is already used today)
    expect(first.map((p) => p.recipe)).toEqual(['s1', 's2', 's4']);
    // 1500 is far outside every share, so it is never planned.
    expect(plan.place.some((p) => p.recipe === 's3')).toBe(false);
  });
  it('limits recipes with meal tags to their slots and never plans snacks', () => {
    const cs = [recipe('porridge', { tags: ['breakfast'] }), recipe('soup', { tags: ['midday'] }), recipe('bar', { tags: ['snack'] })];
    const plan = autoPlan(cs, [], START, goals, none);
    expect(plan.place.filter((p) => p.recipe === 'porridge').every((p) => p.slot === 'breakfast')).toBe(true);
    expect(plan.place.filter((p) => p.recipe === 'soup').every((p) => p.slot === 'midday')).toBe(true);
    expect(plan.place.some((p) => p.recipe === 'bar')).toBe(false);
    expect(plan.unfilled.filter((u) => u.slot === 'afternoon')).toHaveLength(7);
  });
  it('skips and reports recipes that lack the data a goal needs', () => {
    const cs = [recipe('a', { calories: null }), recipe('b', { minutes: null }), recipe('c')];
    const calories = autoPlan(cs, [], START, { ...goals, calories: 1500 }, none);
    expect(calories.skipped).toEqual([{ recipe: 'a', title: 'a', reason: 'no-calories' }]);
    const time = autoPlan(cs, [], START, { ...goals, maxMinutes: 30 }, none);
    expect(time.skipped).toEqual([{ recipe: 'b', title: 'b', reason: 'no-time' }]);
    expect(time.place.some((p) => p.recipe === 'b')).toBe(false);
    // Too slow is simply not offered, and a diet is not a report.
    const strict = autoPlan([recipe('slow', { minutes: 90 }), recipe('meat')], [], START, { ...goals, maxMinutes: 30, diet: 'vegetarian' }, none);
    expect(strict.skipped).toEqual([]);
    expect(strict.place).toEqual([]);
    expect(strict.unfilled[0].reason).toBe('no-recipes');
  });
  it('keeps existing meals, or replaces those in the range', () => {
    const cs = [recipe('s1'), recipe('s2'), recipe('s3')];
    const old = [meal('m1', START, 'midday', 's9'), meal('m2', '2027-01-20', 'midday', 's9')];
    const keep = autoPlan(cs, old, START, goals, none);
    expect(keep.clear).toEqual([]);
    expect(keep.place.some((p) => p.day === START && p.slot === 'midday')).toBe(false);
    const replace = autoPlan(cs, old, START, { ...goals, mode: 'replace' }, none);
    expect(replace.clear).toEqual(['m1']);
    expect(replace.place.some((p) => p.day === START && p.slot === 'midday')).toBe(true);
  });
  it('skips days and single meals, and uses servings per day', () => {
    const cs = [recipe('s1'), recipe('s2'), recipe('s3')];
    const plan = autoPlan(cs, [meal('m1', '2026-12-08', 'breakfast', 's1')], START, { ...goals, mode: 'replace' }, { days: ['2026-12-09'], meals: [slotKey('2026-12-08', 'breakfast')], servings: { '2026-12-10': 5 } });
    expect(plan.place.some((p) => p.day === '2026-12-09')).toBe(false);
    expect(plan.place.some((p) => p.day === '2026-12-08' && p.slot === 'breakfast')).toBe(false);
    expect(plan.clear).toEqual([]);
    expect(plan.place.filter((p) => p.day === '2026-12-10').every((p) => p.servings === 5)).toBe(true);
    expect(plan.place.filter((p) => p.day === '2026-12-11').every((p) => p.servings === 2)).toBe(true);
  });
  it('plans up to four weeks', () => {
    expect(planDays(START, 4)).toHaveLength(28);
    expect(planDays(START, 9)).toHaveLength(28);
    expect(planDays(START, 0)).toHaveLength(7);
  });
  it('applies to the plan', () => {
    const plans = new MealPlans();
    const recipes = new Recipes();
    const meals = new Meals(plans, recipes);
    plans.add(personal, 'Week', 'p1');
    const plan = plans.inSpace(personal)[0].id;
    recipes.add(personal, { title: 'Soup', tags: [], ingredient_groups: [], step_groups: [] } as never, 'r1', 1);
    const row = recipes.entries()[0];
    const r = 'server' in row.target ? `s${row.target.server}` : `l${row.target.local}`;
    let n = 0;
    const placed = meals.applyAuto(personal, plan, { clear: [], place: [{ day: START, slot: 'midday', recipe: r, servings: 2 }] }, () => `k${n++}`);
    expect(placed).toBe(1);
    expect(meals.rows(plan, false)).toHaveLength(1);
  });
});
