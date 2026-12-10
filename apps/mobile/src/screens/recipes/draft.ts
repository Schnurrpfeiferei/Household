// The recipe being written: the form's text, how it becomes a recipe, and where it waits while the app is closed.
import type { TFunction } from 'i18next';

import { NUTRITION_KEYS, formatAmount, parseAmount, type Recipe, type RecipeFields, type Refusal } from '../../features/recipes';
import type { ImportNotes } from '../../features/recipeImport';

export const refusalKeys: Record<Refusal, string> = {
  title: 'error-recipe-title',
  'too-long': 'error-recipe-long',
  number: 'error-recipe-number',
  amount: 'error-recipe-amount',
  unit: 'error-recipe-unit',
  tag: 'error-recipe-tag',
  'too-many': 'error-recipe-many',
  nutrition: 'error-recipe-nutrition',
};

/** What the form holds while a recipe is written: every number is text until it is saved. */
export interface Draft {
  row: string | null;
  title: string;
  description: string;
  servings: string;
  prep: string;
  cook: string;
  source: string;
  tags: string[];
  nutrition: Record<string, string>;
  /** The nutrition values are an AI's estimate (they came from an import). */
  nutritionEstimated: boolean;
  ingredients: { name: string | null; rows: { name: string; amount: string; unit: string; note: string }[] }[];
  steps: { name: string | null; rows: string[] }[];
  /** Set while an imported recipe is being reviewed: what to look at before saving. */
  imported?: ImportNotes;
}

export const blank: Draft = {
  row: null,
  title: '',
  description: '',
  servings: '',
  prep: '',
  cook: '',
  source: '',
  tags: [],
  nutrition: {},
  nutritionEstimated: false,
  ingredients: [{ name: null, rows: [{ name: '', amount: '', unit: '', note: '' }] }],
  steps: [{ name: null, rows: [''] }],
};

const text = (n: number | null | undefined) => (n == null ? '' : String(n));

export function toDraft(row: string | null, r: RecipeFields): Draft {
  return {
    row,
    title: r.title,
    description: r.description ?? '',
    servings: text(r.servings),
    prep: text(r.prep_minutes),
    cook: text(r.cook_minutes),
    source: r.source ?? '',
    tags: r.tags,
    nutrition: Object.fromEntries(NUTRITION_KEYS.map((k) => [k, text(r.nutrition?.[k])])),
    nutritionEstimated: !!r.nutrition?.estimated,
    ingredients: r.ingredient_groups.map((g) => ({
      name: g.name ?? null,
      rows: g.ingredients.map((i) => ({ name: i.name, amount: i.amount == null ? '' : formatAmount(i.amount), unit: i.unit ?? '', note: i.note ?? '' })),
    })),
    steps: r.step_groups.map((g) => ({ name: g.name ?? null, rows: g.steps })),
  };
}

/** The fields of a draft, or what is wrong with a number typed in it. */
export function toFields(d: Draft): RecipeFields | Refusal {
  const whole = (s: string): number | null | 'bad' => {
    const t = s.trim();
    if (!t) return null;
    return /^\d+$/.test(t) ? Number(t) : 'bad';
  };
  const [servings, prep_minutes, cook_minutes] = [whole(d.servings), whole(d.prep), whole(d.cook)];
  if ([servings, prep_minutes, cook_minutes].includes('bad')) return 'number';
  const nutrition: Record<string, number | boolean | null> = {};
  for (const k of NUTRITION_KEYS) {
    const t = (d.nutrition[k] ?? '').trim();
    if (!t) nutrition[k] = null;
    else if (/^\d+(\.\d+)?$/.test(t)) nutrition[k] = Number(t);
    else return 'nutrition';
  }
  if (d.nutritionEstimated && NUTRITION_KEYS.some((k) => nutrition[k] !== null)) nutrition.estimated = true;
  const ingredient_groups = [];
  for (const g of d.ingredients) {
    const ingredients = [];
    for (const r of g.rows) {
      const parsed = parseAmount(r.amount);
      if ('invalid' in parsed) return 'amount';
      ingredients.push({ name: r.name, amount: parsed.amount, unit: r.unit || null, note: r.note });
    }
    ingredient_groups.push({ name: g.name, ingredients });
  }
  return {
    title: d.title,
    description: d.description,
    servings: servings as number | null,
    prep_minutes: prep_minutes as number | null,
    cook_minutes: cook_minutes as number | null,
    ingredient_groups,
    step_groups: d.steps.map((g) => ({ name: g.name, steps: g.rows })),
    tags: d.tags,
    nutrition,
    source: d.source,
  };
}

export const minutes = (r: Recipe, t: TFunction) => {
  const parts = [];
  if (r.prep_minutes != null) parts.push(t('recipes-prep', { count: r.prep_minutes }));
  if (r.cook_minutes != null) parts.push(t('recipes-cook', { count: r.cook_minutes }));
  return parts.join(' · ');
};

/** The parts the editor shows one after the other. */
export const EDITOR_STEPS = ['basics', 'ingredients', 'steps'] as const;
export type EditorStep = (typeof EDITOR_STEPS)[number];

/** A draft kept on the device, so that closing the app does not lose it. */
export interface Kept {
  draft: Draft;
  step: number;
}

/** Reads a kept draft, or null when there is none or it cannot be read. */
export function readKept(text: string | null): Kept | null {
  if (!text) return null;
  try {
    const v = JSON.parse(text) as Partial<Kept>;
    const d = v.draft;
    if (!d || typeof d.title !== 'string' || !Array.isArray(d.ingredients) || !Array.isArray(d.steps) || !Array.isArray(d.tags)) return null;
    const step = typeof v.step === 'number' && v.step >= 0 && v.step < EDITOR_STEPS.length ? Math.floor(v.step) : 0;
    return { draft: { ...blank, ...d }, step };
  } catch {
    return null;
  }
}

/** The kept draft is for this recipe (null: a new one). */
export const keptFor = (kept: Kept | null, row: string | null): Kept | null => (kept && kept.draft.row === row ? kept : null);
