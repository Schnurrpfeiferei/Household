// Scaling recipes to other servings and showing amounts in the preferred unit
// system. Nothing here changes what is saved: a view of a recipe is computed.
//
// Mass and volume convert within themselves; spoons and counts never change;
// a volume is never turned into a mass, because that needs the density of the
// ingredient (out of scope), so cups are never converted to grams.

import { UNIT_GROUPS, formatAmount, type Ingredient, type RecipeFields } from './recipes';

export type UnitSystem = 'metric' | 'imperial';
export const UNIT_SYSTEMS: UnitSystem[] = ['metric', 'imperial'];

const METRIC_UNITS = ['g', 'kg', 'ml', 'l'];
const IMPERIAL_UNITS = ['oz', 'lb', 'fl_oz', 'cup'];

/** Which system a unit belongs to; spoons and counts belong to both. */
export function systemOf(unit: string): UnitSystem | null {
  if (METRIC_UNITS.includes(unit)) return 'metric';
  if (IMPERIAL_UNITS.includes(unit)) return 'imperial';
  return null;
}

const G_PER_OZ = 28.349523125;
const G_PER_LB = 453.59237;
const ML_PER_FL_OZ = 29.5735295625;
const ML_PER_CUP = 236.5882365;

/** Grams or millilitres in `unit`, with which of the two it is. */
function base(amount: number, unit: string): { value: number; kind: 'mass' | 'volume' } | null {
  switch (unit) {
    case 'g': return { value: amount, kind: 'mass' };
    case 'kg': return { value: amount * 1000, kind: 'mass' };
    case 'oz': return { value: amount * G_PER_OZ, kind: 'mass' };
    case 'lb': return { value: amount * G_PER_LB, kind: 'mass' };
    case 'ml': return { value: amount, kind: 'volume' };
    case 'l': return { value: amount * 1000, kind: 'volume' };
    case 'fl_oz': return { value: amount * ML_PER_FL_OZ, kind: 'volume' };
    case 'cup': return { value: amount * ML_PER_CUP, kind: 'volume' };
    default: return null;
  }
}

/** Rounds for a kitchen: whole above 100, one decimal above 10, two below. */
export function nice(value: number): number {
  const digits = value >= 100 ? 0 : value >= 10 ? 1 : 2;
  return Number(value.toFixed(digits));
}

/** The amount and unit written in `system`. A unit already in it, or in neither, stays as it is. */
export function convert(amount: number, unit: string, system: UnitSystem): { amount: number; unit: string } {
  const from = systemOf(unit);
  if (from === null || from === system) return { amount, unit };
  const b = base(amount, unit);
  if (!b) return { amount, unit };
  if (system === 'metric') {
    return b.kind === 'mass'
      ? b.value >= 1000 ? { amount: nice(b.value / 1000), unit: 'kg' } : { amount: nice(b.value), unit: 'g' }
      : b.value >= 1000 ? { amount: nice(b.value / 1000), unit: 'l' } : { amount: nice(b.value), unit: 'ml' };
  }
  return b.kind === 'mass'
    ? b.value >= G_PER_LB ? { amount: nice(b.value / G_PER_LB), unit: 'lb' } : { amount: nice(b.value / G_PER_OZ), unit: 'oz' }
    : b.value >= ML_PER_CUP / 4 ? { amount: nice(b.value / ML_PER_CUP), unit: 'cup' } : { amount: nice(b.value / ML_PER_FL_OZ), unit: 'fl_oz' };
}

/** The amount for `servings` when the recipe is for `base`; empty stays empty. */
export function scale(amount: number | null | undefined, from: number, to: number): number | null {
  if (amount == null || !(from > 0) || !(to > 0)) return null;
  return amount * (to / from);
}

export interface ShownIngredient {
  /** The amount as text, empty when it is unknown. */
  amount: string;
  unit: string | null;
  name: string;
  note: string | null;
}

/** An ingredient as it is shown for `servings` in `system`; the saved one is untouched. */
export function show(i: Ingredient, from: number | null, to: number | null, system: UnitSystem): ShownIngredient {
  let amount = i.amount ?? null;
  let unit = i.unit ?? null;
  if (amount !== null && from !== null && to !== null) amount = scale(amount, from, to);
  if (amount !== null && unit) {
    const converted = convert(amount, unit, system);
    amount = converted.amount;
    unit = converted.unit;
  }
  return { amount: amount === null ? '' : formatAmount(amount), unit, name: i.name, note: i.note ?? null };
}

/** A recipe's ingredient groups as shown. */
export function showGroups(recipe: RecipeFields, servings: number | null, system: UnitSystem) {
  return recipe.ingredient_groups.map((g) => ({
    name: g.name ?? null,
    ingredients: g.ingredients.map((i) => show(i, recipe.servings ?? null, servings, system)),
  }));
}

/** The units a chooser offers: those of the system, spoons and counts, and a saved foreign unit that is still in use. */
export function unitsFor(system: UnitSystem, current: string | null | undefined): string[] {
  const own = system === 'metric' ? ['g', 'kg', 'ml', 'l'] : ['oz', 'lb', 'fl_oz', 'cup'];
  const list = [...own, ...UNIT_GROUPS.spoons, ...UNIT_GROUPS.counts] as string[];
  return current && !list.includes(current) ? [current, ...list] : list;
}

/** Imperial where people measure in cups and ounces, metric elsewhere. */
export function defaultSystem(locale: string): UnitSystem {
  const region = locale.split('-')[1]?.toUpperCase();
  return region === 'US' || region === 'LR' || region === 'MM' ? 'imperial' : 'metric';
}
