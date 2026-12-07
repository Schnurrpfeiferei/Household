// Adding the missing part of a recipe with AI (#29). The server answers with new
// rows only; this puts them into the recipe being edited without touching a row
// that is there. Port of `RecipeFields::with_addition` in the server's
// `protocol/recipe.rs`. The person sees the rows, and saving is the ordinary
// save of a recipe.

import type { IngredientGroup, RecipeFields, StepGroup } from './recipes';

/** The most characters of the message that says what is missing. */
export const MAX_MESSAGE_CHARS = 1000;

export interface RecipeAddition {
  ingredient_groups: IngredientGroup[];
  step_groups: StepGroup[];
}

export type MessageProblem = 'empty' | 'long';

export function messageProblem(message: string): MessageProblem | null {
  if (!message.trim()) return 'empty';
  return [...message].length > MAX_MESSAGE_CHARS ? 'long' : null;
}

export const isEmpty = (a: RecipeAddition): boolean =>
  a.ingredient_groups.every((g) => g.ingredients.length === 0) && a.step_groups.every((g) => g.steps.length === 0);

const sameSection = (a?: string | null, b?: string | null): boolean => {
  const [x, y] = [a?.trim() || null, b?.trim() || null];
  return x === null || y === null ? x === y : x.toLowerCase() === y.toLowerCase();
};
const key = (text: string): string => text.split(/\s+/).filter(Boolean).join(' ').toLowerCase();

function place<G extends { name?: string | null }, R>(
  groups: G[],
  add: G[],
  rows: (g: G) => R[],
  rowKey: (r: R) => string,
  blank: (name: string | null) => G,
): G[] {
  const result = groups.map((g) => ({ ...g }));
  for (const group of add) {
    const name = group.name ?? null;
    let target = result.find((g) => sameSection(g.name, name));
    if (!target) {
      target = blank(name);
      result.push(target);
    }
    const into = rows(target);
    for (const row of rows(group)) {
      const k = rowKey(row);
      if (k && !into.some((r) => rowKey(r) === k)) into.push(row);
    }
  }
  return result;
}

/**
 * The recipe with the rows added: rows go to the section of the same name (or
 * the unnamed one), a section that is not there is added at the end, and a row
 * already in its section is dropped. Existing rows, their order and the
 * servings stay as they are.
 */
export function withAddition(fields: RecipeFields, add: RecipeAddition): RecipeFields {
  // Copies of the rows lists, so that the recipe passed in is not changed.
  const ingredients = fields.ingredient_groups.map((g) => ({ ...g, ingredients: [...g.ingredients] }));
  const steps = fields.step_groups.map((g) => ({ ...g, steps: [...g.steps] }));
  return {
    ...fields,
    ingredient_groups: place(ingredients, add.ingredient_groups, (g) => g.ingredients, (i) => key(i.name), (name) => ({ name, ingredients: [] })),
    step_groups: place(steps, add.step_groups, (g) => g.steps, key, (name) => ({ name, steps: [] })),
  };
}
