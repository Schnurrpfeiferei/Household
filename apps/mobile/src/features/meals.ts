// The meal planner: named plans per space, and recipes in the slots of a day.
// Port of apps/server/src/protocol/meal.rs.

import {
  Collection,
  rowId,
  sameSpace,
  type Creation,
  type Definition,
  type Entity,
  type Pending,
  type Space,
  type Target,
} from '../offline/collection';
import type { Recipe, Recipes } from './recipes';
import { daysBetween, isDay, isLine, plusDays } from './text';

export const SLOTS = ['breakfast', 'midday', 'afternoon'] as const;
export type Slot = (typeof SLOTS)[number];
export const MAX_NAME_CHARS = 200;
export const MAX_SERVINGS = 1000;
export const MAX_RANGE_DAYS = 366;

export type Refusal = 'name' | 'day' | 'slot' | 'servings' | 'recipe' | 'plan' | 'prep';

// --- Plans ---

export interface MealPlan extends Entity {
  name: string;
}
export interface CreateMealPlan extends Creation {
  name: string;
}
export type PlanOp = { rename: string } | { delete: true };

const planDefinition: Definition<MealPlan, CreateMealPlan, PlanOp> = {
  fromCreate: ({ key: _key, ...rest }) => ({ ...rest, id: 0, version: 0 }),
  apply: (plan, op) => ('rename' in op ? { ...plan, name: op.rename } : null),
  createRequest: (create) => ({ method: 'POST', path: '/api/meal-plans', body: create }),
  opRequest: (op, id) =>
    'rename' in op
      ? { method: 'PUT', path: `/api/meal-plans/${id}`, body: { name: op.rename } }
      : { method: 'DELETE', path: `/api/meal-plans/${id}` },
};

export class MealPlans extends Collection<MealPlan, CreateMealPlan, PlanOp> {
  constructor() {
    super(planDefinition);
  }

  add(space: Space, name: string, key: string): Refusal | null {
    const tidy = name.trim();
    if (!tidy || !isLine(tidy, MAX_NAME_CHARS)) return 'name';
    this.create({ key, space, name: tidy });
    return null;
  }

  rename(target: Target, name: string): Refusal | null {
    const tidy = name.trim();
    if (!tidy || !isLine(tidy, MAX_NAME_CHARS)) return 'name';
    this.change(target, { rename: tidy });
    return null;
  }

  remove(target: Target): void {
    this.change(target, { delete: true });
  }

  inSpace(space: Space): { id: string; name: string }[] {
    return this.entries()
      .filter((e) => sameSpace(e.data.space, space))
      .sort((a, b) => a.data.name.toLowerCase().localeCompare(b.data.name.toLowerCase()) || a.order - b.order)
      .map((e) => ({ id: rowId(e.target), name: e.data.name }));
  }
}

// --- Meals ---

export interface MealFields {
  day: string;
  slot: string;
  servings: number;
  /** The server's id of the plan, or the creation key of one made on this device. */
  plan?: number | null;
  planKey?: string | null;
  /** The server's id of the recipe, or the creation key of one made on this device. */
  recipe?: number | null;
  recipeKey?: string | null;
  /** Meal prep: the cooking meal this one is a leftover of (server id, or creation key). */
  leftoverOf?: number | null;
  leftoverKey?: string | null;
}
export interface Meal extends Entity, MealFields {}
export interface CreateMeal extends Creation, MealFields {}
export type MealOp = { edit: MealFields } | { delete: true };

export interface MealRow {
  id: string;
  day: string;
  slot: string;
  servings: number;
  /** The row id of the recipe, in `Recipes`. */
  recipe: string;
  title: string;
  /** Per serving; null when the recipe has none. */
  calories: number | null;
  waiting: boolean;
  /** The row id of the cooking meal when this is a leftover; null for any other meal. */
  leftoverOf: string | null;
  /** For a cooking meal: the servings of its leftovers added up. */
  leftoverServings: number;
}

const wire = (
  { planKey, plan, recipeKey, recipe, leftoverKey, leftoverOf, ...rest }: MealFields,
  plans: MealPlans,
  recipes: Recipes,
  meals: { aliasOf(key: string): number | undefined },
  space: Space,
) => {
  const p = planKey ? plans.aliasOf(planKey) : undefined;
  const r = recipeKey ? recipes.aliasOf(recipeKey) : undefined;
  const l = leftoverKey ? meals.aliasOf(leftoverKey) : undefined;
  const of = l !== undefined ? l : leftoverOf;
  return {
    ...rest,
    space,
    ...(of != null ? { leftover_of: of } : {}),
    ...(p !== undefined ? { plan: p } : plan != null ? { plan } : {}),
    ...(r !== undefined ? { recipe: r } : recipe != null ? { recipe } : {}),
  };
};

const mealDefinition = (plans: MealPlans, recipes: Recipes, own: { aliasOf(key: string): number | undefined }): Definition<Meal, CreateMeal, MealOp> => ({
  fromCreate: ({ key: _key, ...rest }) => ({ ...rest, id: 0, version: 0 }),
  apply: (meal, op) => ('edit' in op ? { ...meal, ...op.edit } : null),
  createRequest: (create) => ({ method: 'POST', path: '/api/meals', body: { ...wire(create, plans, recipes, own, create.space), key: create.key } }),
  opRequest: (op, id) =>
    'edit' in op
      ? { method: 'PUT', path: `/api/meals/${id}`, body: wire(op.edit, plans, recipes, own, { kind: 'personal' }) }
      : { method: 'DELETE', path: `/api/meals/${id}` },
});

export class Meals extends Collection<Meal, CreateMeal, MealOp> {
  constructor(
    private readonly plans: MealPlans,
    private readonly recipes: Recipes,
  ) {
    const alias = { aliasOf: (key: string) => this.aliasOf(key) };
    super(mealDefinition(plans, recipes, alias));
  }

  /** A meal waits until the server has its plan and recipe; if one was refused, the meal is dropped. */
  override next(): Pending<CreateMeal, MealOp> | null {
    for (;;) {
      const pending = super.next();
      if (!pending) return null;
      const f = 'create' in pending ? pending.create : 'edit' in pending.op ? pending.op.edit : null;
      let wait = false;
      let dead = false;
      for (const [key, owner] of [[f?.planKey, this.plans], [f?.recipeKey, this.recipes], [f?.leftoverKey, this]] as const) {
        if (!key || owner.aliasOf(key) !== undefined) continue;
        if (owner.hasCreate(key)) wait = true;
        else dead = true;
      }
      if (dead) {
        this.refused();
        continue;
      }
      return wait ? null : pending;
    }
  }

  private rowOf(key: string | null | undefined, id: number | null | undefined, owner: { aliasOf(k: string): number | undefined }): string | null {
    if (key) {
      const alias = owner.aliasOf(key);
      return alias !== undefined ? `s${alias}` : `l${key}`;
    }
    return id != null ? `s${id}` : null;
  }

  private leftoverRow = (m: MealFields) => this.rowOf(m.leftoverKey, m.leftoverOf, this);
  private planOf = (m: MealFields) => this.rowOf(m.planKey, m.plan, this.plans);
  private recipeOf = (m: MealFields) => this.rowOf(m.recipeKey, m.recipe, this.recipes);

  private parts(space: Space, planRow: string, recipeRow: string): Pick<MealFields, 'plan' | 'planKey' | 'recipe' | 'recipeKey'> | Refusal {
    const plan = this.plans.entries().find((e) => rowId(e.target) === planRow);
    if (!plan || !sameSpace(plan.data.space, space)) return 'plan';
    // A plan only offers the recipes of its own space.
    const recipe = this.recipes.entries().find((e) => rowId(e.target) === recipeRow);
    if (!recipe || !sameSpace(recipe.data.space, space)) return 'recipe';
    return {
      ...('server' in plan.target ? { plan: plan.target.server, planKey: null } : { plan: null, planKey: plan.target.local }),
      ...('server' in recipe.target ? { recipe: recipe.target.server, recipeKey: null } : { recipe: null, recipeKey: recipe.target.local }),
    };
  }

  private check(day: string, slot: string, servings: number): Refusal | null {
    if (!isDay(day)) return 'day';
    if (!(SLOTS as readonly string[]).includes(slot)) return 'slot';
    if (!Number.isInteger(servings) || servings < 1 || servings > MAX_SERVINGS) return 'servings';
    return null;
  }

  add(space: Space, planRow: string, day: string, slot: string, recipeRow: string, servings: number, key: string): Refusal | null {
    const refusal = this.check(day, slot, servings);
    if (refusal) return refusal;
    const parts = this.parts(space, planRow, recipeRow);
    if (typeof parts === 'string') return parts;
    this.create({ key, space, day, slot, servings, ...parts });
    return null;
  }

  /** The live meals of a plan with their cooking meal resolved: a leftover whose cooking meal is gone counts as a normal meal. */
  private live(planRow: string) {
    const all = this.entries().filter((e) => this.planOf(e.data) === planRow);
    const ids = new Set(all.map((e) => rowId(e.target)));
    return all.map((e) => {
      const parent = this.leftoverRow(e.data);
      return { entry: e, row: rowId(e.target), parent: parent && ids.has(parent) ? parent : null };
    });
  }

  /** Strictly later than `first`: a later day, or the same day in a later slot. */
  private static after(day: string, slot: string, first: { day: string; slot: string }): boolean {
    return day > first.day || (day === first.day && SLOTS.indexOf(slot as Slot) > SLOTS.indexOf(first.slot as Slot));
  }

  /** Swaps the recipe of a meal, or changes its servings, day or slot. A meal in a meal prep keeps its recipe and its order. */
  edit(target: Target, fields: { day: string; slot: string; recipeRow: string; servings: number }): Refusal | null {
    const entry = this.entries().find((e) => rowId(e.target) === rowId(target));
    if (!entry) return 'plan';
    const refusal = this.check(fields.day, fields.slot, fields.servings);
    if (refusal) return refusal;
    const planRow = this.planOf(entry.data);
    if (!planRow) return 'plan';
    const mine = rowId(target);
    const group = this.live(planRow);
    const me = group.find((g) => g.row === mine);
    const keepsRecipe = this.recipeOf(entry.data) === fields.recipeRow;
    const leftovers = group.filter((g) => g.parent === mine);
    if (leftovers.length > 0) {
      if (!keepsRecipe) return 'prep';
      if (leftovers.some((l) => !Meals.after(l.entry.data.day, l.entry.data.slot, fields))) return 'prep';
    }
    if (me?.parent) {
      const cook = group.find((g) => g.row === me.parent);
      if (!keepsRecipe) return 'prep';
      if (cook && !Meals.after(fields.day, fields.slot, cook.entry.data)) return 'prep';
    }
    const parts = this.parts(entry.data.space, planRow, fields.recipeRow);
    if (typeof parts === 'string') return parts;
    const keep = me?.parent ? { leftoverOf: entry.data.leftoverOf ?? null, leftoverKey: entry.data.leftoverKey ?? null } : {};
    this.change(target, { edit: { day: fields.day, slot: fields.slot, servings: fields.servings, ...parts, ...keep } });
    return null;
  }

  /** Plans leftovers of a cooking meal: the same recipe, strictly later, and the cooking meal cannot itself be a leftover. */
  addLeftover(cookRow: string, day: string, slot: string, servings: number, key: string): Refusal | null {
    const cook = this.entries().find((e) => rowId(e.target) === cookRow);
    if (!cook) return 'plan';
    const refusal = this.check(day, slot, servings);
    if (refusal) return refusal;
    const planRow = this.planOf(cook.data);
    const recipeRow = this.recipeOf(cook.data);
    if (!planRow || !recipeRow) return 'plan';
    const me = this.live(planRow).find((g) => g.row === cookRow);
    if (me?.parent || !Meals.after(day, slot, cook.data)) return 'prep';
    const parts = this.parts(cook.data.space, planRow, recipeRow);
    if (typeof parts === 'string') return parts;
    const link = 'server' in cook.target ? { leftoverOf: cook.target.server, leftoverKey: null } : { leftoverOf: null, leftoverKey: cook.target.local };
    this.create({ key, space: cook.data.space, day, slot, servings, ...parts, ...link });
    return null;
  }

  /** Ends the meal prep of a cooking meal: its leftovers become normal meals. */
  endPrep(cookRow: string): void {
    const cook = this.entries().find((e) => rowId(e.target) === cookRow);
    const planRow = cook ? this.planOf(cook.data) : null;
    if (!cook || !planRow) return;
    for (const g of this.live(planRow)) {
      if (g.parent !== cookRow) continue;
      const { leftoverOf: _a, leftoverKey: _b, ...rest } = g.entry.data;
      const { id: _id, version: _v, space: _s, ...fields } = rest as MealFields & { id?: number; version?: number; space?: Space };
      this.change(g.entry.target, { edit: { ...fields, leftoverOf: null, leftoverKey: null } });
    }
  }

  remove(target: Target): void {
    this.change(target, { delete: true });
  }

  /** Puts an auto plan in the plan: clears what it replaces, then adds each meal. Returns how many were placed. */
  applyAuto(space: Space, planRow: string, plan: { clear: string[]; place: { day: string; slot: string; recipe: string; servings: number }[] }, newKey: () => string): number {
    for (const row of plan.clear) {
      const target = this.target(row);
      if (target) this.remove(target);
    }
    let placed = 0;
    for (const p of plan.place) if (this.add(space, planRow, p.day, p.slot, p.recipe, p.servings, newKey()) === null) placed += 1;
    return placed;
  }

  /** The recipes a plan offers: those of its own space, by title. */
  recipesFor(space: Space): { id: string; title: string }[] {
    return this.recipes
      .entries()
      .filter((e) => sameSpace(e.data.space, space))
      .sort((a, b) => a.data.title.toLowerCase().localeCompare(b.data.title.toLowerCase()) || a.order - b.order)
      .map((e) => ({ id: rowId(e.target), title: e.data.title }));
  }

  /** The meals of a plan. A meal whose recipe is gone is not shown: its slot is empty. */
  rows(planRow: string, showWaiting: boolean): MealRow[] {
    const rows: MealRow[] = [];
    for (const e of this.entries()) {
      if (this.planOf(e.data) !== planRow) continue;
      const recipeRow = this.recipeOf(e.data);
      const recipe: Recipe | null = recipeRow ? this.recipes.find(recipeRow) : null;
      if (!recipeRow || !recipe) continue;
      const parent = this.leftoverRow(e.data);
      rows.push({
        id: rowId(e.target),
        day: e.data.day,
        slot: e.data.slot,
        servings: e.data.servings,
        recipe: recipeRow,
        title: recipe.title,
        calories: recipe.nutrition?.calories ?? null,
        waiting: showWaiting && e.waiting,
        leftoverOf: parent,
        leftoverServings: 0,
      });
    }
    // A leftover whose cooking meal is gone is a normal meal.
    const ids = new Set(rows.map((r) => r.id));
    for (const r of rows) if (r.leftoverOf && !ids.has(r.leftoverOf)) r.leftoverOf = null;
    for (const r of rows) {
      const cook = r.leftoverOf ? rows.find((c) => c.id === r.leftoverOf) : null;
      if (cook) cook.leftoverServings += r.servings;
    }
    return rows.sort((a, b) => a.day.localeCompare(b.day) || SLOTS.indexOf(a.slot as Slot) - SLOTS.indexOf(b.slot as Slot) || a.id.localeCompare(b.id));
  }

  /** What is planned on `day` in each slot, for every plan of `space`, e.g. for Today. */
  onDay(day: string, showWaiting: boolean): { plan: string; name: string; rows: MealRow[] }[] {
    return this.plans
      .entries()
      .map((p) => ({ plan: rowId(p.target), name: p.data.name }))
      .map((p) => ({ ...p, rows: this.rows(p.plan, showWaiting).filter((r) => r.day === day) }))
      .filter((p) => p.rows.length > 0);
  }
}

// --- Days and weeks ---

/** The Monday of the week of `day`. */
export function weekStart(day: string): string {
  const weekday = (new Date(`${day}T12:00:00`).getDay() + 6) % 7;
  return plusDays(day, -weekday);
}

export const weekDays = (start: string): string[] => Array.from({ length: 7 }, (_, i) => plusDays(start, i));

/**
 * Estimated calories of one person for a day: one serving of each planned
 * recipe, from the calories per serving of the recipes. `incomplete` when a
 * recipe has no value, so the sum is not the whole day.
 */
export function dayCalories(rows: MealRow[]): { kcal: number; incomplete: boolean } | null {
  if (rows.length === 0) return null;
  const known = rows.filter((r) => r.calories != null);
  return { kcal: Math.round(known.reduce((sum, r) => sum + (r.calories ?? 0), 0)), incomplete: known.length < rows.length };
}

// --- A range onto a shopping list ---

export type RangeKind = 'next2' | 'next3' | 'week' | 'plan' | 'custom';

/** The first and last day of a range, or null when it cannot be one. */
export function rangeOf(kind: RangeKind, today: string, shownWeek: string, rows: MealRow[], custom?: { from: string; to: string }): { from: string; to: string } | null {
  let range: { from: string; to: string } | null;
  if (kind === 'next2') range = { from: today, to: plusDays(today, 1) };
  else if (kind === 'next3') range = { from: today, to: plusDays(today, 2) };
  else if (kind === 'week') range = { from: shownWeek, to: plusDays(shownWeek, 6) };
  else if (kind === 'plan') range = rows.length ? { from: rows[0].day, to: rows[rows.length - 1].day } : null;
  else range = custom ?? null;
  if (!range || !isDay(range.from) || !isDay(range.to)) return null;
  const days = daysBetween(range.from, range.to);
  return days >= 0 && days < MAX_RANGE_DAYS ? range : null;
}

/** The meals inside a range, shown before anything is added. */
export const inRange = (rows: MealRow[], range: { from: string; to: string }): MealRow[] =>
  rows.filter((r) => r.day >= range.from && r.day <= range.to && !r.leftoverOf);

export type AddPlanResult = 'offline' | 'waiting' | 'empty' | 'failed' | { added: number; merged: number; skipped: string[] };

/** Asks the server to put the planned recipes of a range on a list. Needs a connection; an empty range is never sent. */
export async function addRange(
  args: { plan: number | null; list: number | null; range: { from: string; to: string } | null; meals: number; offline: boolean; language: string },
  send: (path: string, body: unknown) => Promise<{ added: number; merged: number; skipped?: string[] }>,
): Promise<AddPlanResult> {
  if (args.offline) return 'offline';
  if (!args.range || args.meals === 0) return 'empty';
  if (args.plan === null || args.list === null) return 'waiting';
  try {
    const done = await send(`/api/meal-plans/${args.plan}/shopping`, { list: args.list, from: args.range.from, to: args.range.to, language: args.language });
    return { added: done.added, merged: done.merged, skipped: done.skipped ?? [] };
  } catch {
    return 'failed';
  }
}
