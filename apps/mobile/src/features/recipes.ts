// Recipes. Port of apps/server/src/protocol/recipe.rs: the same lists of units
// and tags, the same limits, so that the app and the server agree on what is
// accepted.

import {
  Collection,
  rowId,
  sameSpace,
  type Creation,
  type Definition,
  type Entity,
  type Space,
  type Target,
} from '../offline/collection';
import { chars, hasControl, isLine, tidyText } from './text';

export const MAX_TITLE_CHARS = 200;
export const MAX_DESCRIPTION_CHARS = 2000;
export const MAX_SOURCE_CHARS = 500;
export const MAX_SERVINGS = 1000;
export const MAX_MINUTES = 10_000;
export const MAX_GROUPS = 20;
export const MAX_ROWS = 200;
export const MAX_GROUP_NAME_CHARS = 100;
export const MAX_INGREDIENT_CHARS = 200;
export const MAX_STEP_CHARS = 2000;
export const MAX_AMOUNT = 1_000_000;

/** Units by group; texts are `unit-<key>`. */
export const UNIT_GROUPS = {
  mass: ['g', 'kg', 'oz', 'lb'],
  volume: ['ml', 'l', 'fl_oz', 'cup'],
  spoons: ['tsp', 'tbsp'],
  counts: ['piece', 'pinch', 'clove', 'slice', 'can', 'pack', 'bunch'],
} as const;
export const UNITS: string[] = Object.values(UNIT_GROUPS).flat();

/** Tags by group; texts are `tag-<key>`, groups `tag-group-<group>`. */
export const TAG_GROUPS = {
  cuisine: ['italian', 'french', 'german', 'spanish', 'asian', 'mexican', 'american', 'mediterranean', 'indian'],
  dish: ['starter', 'main', 'side', 'soup', 'salad', 'dessert', 'baking', 'drink', 'sauce'],
  diet: ['vegetarian', 'vegan', 'gluten_free', 'dairy_free', 'nut_free'],
  nutrition: ['high_protein', 'low_carb', 'low_fat', 'low_sugar'],
  time: ['under_15', 'under_30', 'under_60', 'slow'],
  meal: ['breakfast', 'midday', 'afternoon', 'snack'],
} as const;
export const MEALS: string[] = [...TAG_GROUPS.meal];
export const TAGS: string[] = Object.values(TAG_GROUPS).flat();

export interface Ingredient {
  name: string;
  amount?: number | null;
  unit?: string | null;
  note?: string | null;
}
export interface IngredientGroup {
  name?: string | null;
  ingredients: Ingredient[];
}
export interface StepGroup {
  name?: string | null;
  steps: string[];
}
export interface Nutrition {
  calories?: number | null;
  protein?: number | null;
  carbs?: number | null;
  fat?: number | null;
  fiber?: number | null;
  sugar?: number | null;
  /** An AI made the values up from the ingredients; the recipe did not say. */
  estimated?: boolean;
}
export const NUTRITION_KEYS = ['calories', 'protein', 'carbs', 'fat', 'fiber', 'sugar'] as const;

export interface RecipeFields {
  title: string;
  description?: string | null;
  servings?: number | null;
  prep_minutes?: number | null;
  cook_minutes?: number | null;
  ingredient_groups: IngredientGroup[];
  step_groups: StepGroup[];
  tags: string[];
  nutrition?: Nutrition | null;
  source?: string | null;
}

export interface Recipe extends Entity, RecipeFields {
  /** When it was made, in milliseconds since the Unix epoch. */
  created: number;
}
export interface CreateRecipe extends Creation, RecipeFields {
  /** Only for ordering before the server has seen it; the server sets its own. */
  created: number;
}
export type RecipeOp = { edit: RecipeFields } | { delete: true };

export type Refusal = 'title' | 'too-long' | 'number' | 'amount' | 'unit' | 'tag' | 'too-many' | 'nutrition';

const isWhole = (n: number | null | undefined, max: number) =>
  n == null || (Number.isInteger(n) && n >= 1 && n <= max);

/** The amount a person typed: a number, nothing, or null when it is not one of `2`, `1.5` and `1/2`. */
export function parseAmount(text: string): { amount: number | null } | { invalid: true } {
  const t = text.trim();
  if (!t) return { amount: null };
  let value: number;
  if (/^\d+(\.\d+)?$/.test(t)) value = Number(t);
  else if (/^\d+\s*\/\s*\d+$/.test(t)) {
    const [a, b] = t.split('/').map((p) => Number(p.trim()));
    if (b === 0) return { invalid: true };
    value = a / b;
  } else return { invalid: true };
  return value > 0 && value <= MAX_AMOUNT ? { amount: value } : { invalid: true };
}

/** An amount for people: at most two decimals, no trailing zeros. */
export const formatAmount = (amount: number): string => String(Number(amount.toFixed(2)));

const tidyName = (name: string | null | undefined): string | null => tidyText(name);

/** Trims text, drops empty rows, and checks everything the server checks. */
export function tidy(fields: RecipeFields): { fields: RecipeFields } | { refusal: Refusal } {
  const title = fields.title.trim();
  if (!title || !isLine(title, MAX_TITLE_CHARS)) return { refusal: 'title' };
  const description = tidyText(fields.description);
  if (description !== null && (chars(description) > MAX_DESCRIPTION_CHARS || /[\u0000-\u0009\u000b-\u001f\u007f-\u009f]/.test(description))) {
    return { refusal: 'too-long' };
  }
  const source = tidyText(fields.source);
  if (source !== null && !isLine(source, MAX_SOURCE_CHARS)) return { refusal: 'too-long' };
  if (!isWhole(fields.servings, MAX_SERVINGS) || !isWhole(fields.prep_minutes, MAX_MINUTES) || !isWhole(fields.cook_minutes, MAX_MINUTES)) {
    return { refusal: 'number' };
  }
  if (fields.ingredient_groups.length > MAX_GROUPS || fields.step_groups.length > MAX_GROUPS) return { refusal: 'too-many' };
  const ingredient_groups: IngredientGroup[] = [];
  for (const group of fields.ingredient_groups) {
    const name = tidyName(group.name);
    if (name !== null && !isLine(name, MAX_GROUP_NAME_CHARS)) return { refusal: 'too-long' };
    const ingredients: Ingredient[] = [];
    for (const row of group.ingredients) {
      const rowName = row.name.trim();
      if (!rowName) continue;
      const note = tidyText(row.note);
      const unit = tidyText(row.unit);
      if (!isLine(rowName, MAX_INGREDIENT_CHARS) || (note !== null && !isLine(note, MAX_INGREDIENT_CHARS))) return { refusal: 'too-long' };
      if (row.amount != null && (!Number.isFinite(row.amount) || row.amount <= 0 || row.amount > MAX_AMOUNT)) return { refusal: 'amount' };
      if (unit !== null && !UNITS.includes(unit)) return { refusal: 'unit' };
      ingredients.push({ name: rowName, amount: row.amount ?? null, unit, note });
    }
    ingredient_groups.push({ name, ingredients });
  }
  const step_groups: StepGroup[] = [];
  for (const group of fields.step_groups) {
    const name = tidyName(group.name);
    if (name !== null && !isLine(name, MAX_GROUP_NAME_CHARS)) return { refusal: 'too-long' };
    const steps = group.steps.map((s) => s.trim()).filter(Boolean);
    if (steps.some((s) => chars(s) > MAX_STEP_CHARS || /[\u0000-\u0009\u000b-\u001f\u007f-\u009f]/.test(s))) return { refusal: 'too-long' };
    step_groups.push({ name, steps });
  }
  if (
    ingredient_groups.reduce((n, g) => n + g.ingredients.length, 0) > MAX_ROWS ||
    step_groups.reduce((n, g) => n + g.steps.length, 0) > MAX_ROWS
  ) {
    return { refusal: 'too-many' };
  }
  if (new Set(fields.tags).size !== fields.tags.length || fields.tags.some((t) => !TAGS.includes(t)) || fields.tags.filter((t) => MEALS.includes(t)).length > 1) {
    return { refusal: 'tag' };
  }
  let nutrition: Nutrition | null = null;
  if (fields.nutrition) {
    const entries = NUTRITION_KEYS.map((k) => [k, fields.nutrition?.[k] ?? null] as const);
    if (entries.some(([, v]) => v !== null && (!Number.isFinite(v) || v < 0 || v > 100_000))) return { refusal: 'nutrition' };
    if (entries.some(([, v]) => v !== null)) {
      nutrition = Object.fromEntries(entries) as Nutrition;
      if (fields.nutrition.estimated) nutrition.estimated = true;
    }
  }
  return {
    fields: {
      title,
      description,
      servings: fields.servings ?? null,
      prep_minutes: fields.prep_minutes ?? null,
      cook_minutes: fields.cook_minutes ?? null,
      ingredient_groups,
      step_groups,
      tags: fields.tags,
      nutrition,
      source,
    },
  };
}

// --- Sections: added, renamed, reordered and removed without losing rows ---

type Group = { name?: string | null };
type Rows<T> = T & { ingredients?: unknown[]; steps?: unknown[] };

/** A new, empty section at the end. */
export function addGroup<G extends Group>(groups: G[], empty: G): G[] {
  return groups.length >= MAX_GROUPS ? groups : [...groups, empty];
}

export function renameGroup<G extends Group>(groups: G[], index: number, name: string): G[] {
  return groups.map((g, i) => (i === index ? { ...g, name } : g));
}

/** Moves a section one place up (-1) or down (+1); the rows go with it. */
export function moveGroup<G extends Group>(groups: G[], index: number, by: -1 | 1): G[] {
  const to = index + by;
  if (to < 0 || to >= groups.length) return groups;
  const next = [...groups];
  [next[index], next[to]] = [next[to], next[index]];
  return next;
}

/** Removes a section's name and heading, and puts its rows in the section before it (or after it when it is the first). */
export function removeGroup<G extends Rows<Group>>(groups: G[], index: number): G[] {
  if (groups.length <= 1) return groups.map((g) => ({ ...g, name: null }));
  const key = 'ingredients' in groups[index] ? 'ingredients' : 'steps';
  const into = index > 0 ? index - 1 : 1;
  const rows = groups[index][key] as unknown[];
  return groups
    .map((g, i) => {
      if (i !== into) return g;
      const own = g[key] as unknown[];
      return { ...g, [key]: index > 0 ? [...own, ...rows] : [...rows, ...own] };
    })
    .filter((_, i) => i !== index);
}

/** The number of the first step of each section: numbers continue across sections. */
export function stepStarts(groups: StepGroup[]): number[] {
  let next = 1;
  return groups.map((g) => {
    const start = next;
    next += g.steps.length;
    return start;
  });
}

/** Whether the recipe has named sections, or is a plain list. */
export const hasSections = (groups: Group[]): boolean => groups.some((g) => !!g.name);

// --- The collection ---

const definition: Definition<Recipe, CreateRecipe, RecipeOp> = {
  fromCreate: ({ key: _key, ...rest }) => ({ ...rest, id: 0, version: 0 }),
  apply: (recipe, op) => ('edit' in op ? { ...recipe, ...op.edit } : null),
  createRequest: ({ created: _created, ...create }) => ({ method: 'POST', path: '/api/recipes', body: create }),
  opRequest: (op, id) =>
    'edit' in op
      ? { method: 'PUT', path: `/api/recipes/${id}`, body: op.edit }
      : { method: 'DELETE', path: `/api/recipes/${id}` },
};

export type Sort = 'newest' | 'az' | 'quickest';

export interface RecipeRow {
  id: string;
  recipe: Recipe;
  total: number | null;
  waiting: boolean;
}

export interface RecipeFilter {
  search: string;
  /** A meal tag, or null for every meal. */
  meal: string | null;
  /** Tags that all have to be on the recipe; meal tags are chosen with `meal`. */
  tags: string[];
  sort: Sort;
}

/** Minutes to prepare and cook together; null when neither is known. */
export const totalMinutes = (r: RecipeFields): number | null =>
  r.prep_minutes == null && r.cook_minutes == null ? null : (r.prep_minutes ?? 0) + (r.cook_minutes ?? 0);

/** Whether every word is in the title or an ingredient name, ignoring case. */
export function matches(recipe: RecipeFields, search: string): boolean {
  const haystack = [recipe.title, ...recipe.ingredient_groups.flatMap((g) => g.ingredients.map((i) => i.name))]
    .join('\n')
    .toLowerCase();
  return search
    .split(/\s+/)
    .filter(Boolean)
    .every((word) => haystack.includes(word.toLowerCase()));
}

export class Recipes extends Collection<Recipe, CreateRecipe, RecipeOp> {
  constructor() {
    super(definition);
  }

  add(space: Space, fields: RecipeFields, key: string, now: number): Refusal | null {
    const result = tidy(fields);
    if ('refusal' in result) return result.refusal;
    this.create({ key, space, created: now, ...result.fields });
    return null;
  }

  edit(target: Target, fields: RecipeFields): Refusal | null {
    const result = tidy(fields);
    if ('refusal' in result) return result.refusal;
    this.change(target, { edit: result.fields });
    return null;
  }

  remove(target: Target): void {
    this.change(target, { delete: true });
  }

  /** The recipe of a row id, with the queue applied. */
  find(id: string): Recipe | null {
    // A row made here keeps its first id after the server names it.
    const target = this.target(id);
    const row = target ? rowId(target) : id;
    return this.entries().find((e) => rowId(e.target) === row)?.data ?? null;
  }

  /**
   * The recipes of `space` that match the filter, and how many there are in
   * each meal among those that match everything but the meal.
   */
  rows(space: Space, filter: RecipeFilter, showWaiting: boolean): { rows: RecipeRow[]; counts: Record<string, number>; total: number } {
    const home = this.entries().filter((e) => sameSpace(e.data.space, space));
    const base = home.filter(
      (e) => matches(e.data, filter.search) && filter.tags.every((t) => e.data.tags.includes(t)),
    );
    const counts: Record<string, number> = { all: base.length };
    for (const meal of MEALS) counts[meal] = base.filter((e) => e.data.tags.includes(meal)).length;
    const shown = base.filter((e) => filter.meal === null || e.data.tags.includes(filter.meal));
    shown.sort((a, b) => {
      if (filter.sort === 'az') {
        const byTitle = a.data.title.toLowerCase().localeCompare(b.data.title.toLowerCase());
        if (byTitle !== 0) return byTitle;
      } else if (filter.sort === 'quickest') {
        const [x, y] = [totalMinutes(a.data), totalMinutes(b.data)];
        if (x !== y) return x === null ? 1 : y === null ? -1 : x - y;
      } else if (a.data.created !== b.data.created) return b.data.created - a.data.created;
      return b.order - a.order;
    });
    return {
      total: home.length,
      counts,
      rows: shown.map((e) => ({ id: rowId(e.target), recipe: e.data, total: totalMinutes(e.data), waiting: showWaiting && e.waiting })),
    };
  }
}

// The text of a step may not have control characters other than a line break.
export const stepOk = (step: string): boolean => !hasControl(step.replace(/\n/g, ''));
