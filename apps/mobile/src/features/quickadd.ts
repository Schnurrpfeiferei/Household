// Quick add: one place that makes the common things from a few fields.
// Each kind goes through the collection's own `add`, so the checks and the
// offline queue are the ones of the screen of that kind.

import type { Hub } from '../data/hub';
import type { Space } from '../offline/collection';
import { entryColors } from './calendar';
import { repeatKinds } from './tasks';
import { isDay } from './text';

/** What can be made here by typing. A document is a file and is sent by the screen. */
export const KINDS = ['task', 'chore', 'event', 'note', 'recipe', 'shopping', 'meal', 'expense', 'receipt', 'document'] as const;
export type Kind = (typeof KINDS)[number];

export interface Fields {
  /** The title, name, shop or text: the one thing every kind needs. */
  text: string;
  /** A day, for events, meals, expenses and receipts. */
  day: string;
  /** An amount, for expenses and receipts, or a quantity for shopping. */
  amount: string;
  /** Days between two times, for a chore. */
  every: string;
  /** A row id: the shopping list, the meal plan or the expense category. */
  where: string;
  /** The recipe of a meal. */
  recipe: string;
  slot: string;
  servings: string;
  /** The day a task is due; none when empty or missing. */
  due?: string;
}

export const emptyFields = (day: string): Fields => ({ text: '', day, amount: '', every: '7', where: '', recipe: '', slot: 'midday', servings: '2' });

const errors = {
  task: { title: 'error-task-title', note: 'error-task-note', due: 'error-task-due', assignee: 'error-task-assignee', interval: 'error-task-interval' },
  event: { title: 'error-entry-title', color: 'error-entry-color', day: 'error-entry-day' },
  note: { empty: 'error-note-empty', title: 'error-note-title', text: 'error-note-text' },
  recipe: { title: 'error-recipe-title', 'too-long': 'error-recipe-long', number: 'error-recipe-number', amount: 'error-recipe-amount', unit: 'error-recipe-unit', tag: 'error-recipe-tag', 'too-many': 'error-recipe-many', nutrition: 'error-recipe-nutrition' },
  shopping: { name: 'error-shopping-name', amount: 'error-shopping-amount', unit: 'error-shopping-unit', list: 'error-shopping-list' },
  meal: { name: 'error-plan-name', day: 'error-plan-day', slot: 'error-plan-slot', servings: 'error-plan-servings', recipe: 'error-plan-recipe', plan: 'error-plan-plan', prep: 'error-plan-prep' },
  money: { name: 'error-money-name', amount: 'error-money-amount', day: 'error-money-day', note: 'error-money-note', category: 'error-money-category', split: 'error-money-split' },
  receipt: { shop: 'receipts-error-shop', amount: 'error-money-amount', day: 'error-money-day', item: 'receipts-error-item', category: 'error-money-category', items: 'receipts-error-items', mismatch: 'receipts-error-mismatch', done: 'receipts-error-done', split: 'error-money-split', gone: 'receipts-error-gone' },
} as const;

const key = (map: Record<string, string>, refusal: string | null): string | null => (refusal === null ? null : (map[refusal] ?? 'error-bad-request'));

/** The positive whole or decimal amount of a shopping line, or null for none; `false` when it is not one. */
function quantity(text: string): number | null | false {
  const t = text.trim();
  if (!t) return null;
  const n = Number(t.replace(',', '.'));
  return Number.isFinite(n) && n > 0 ? n : false;
}

/**
 * Makes one thing in `space`. Returns the i18n key of what is wrong, or null when it was
 * queued. Nothing is queued on a refusal. `id` is the creation key, so that a retry makes it once.
 */
export function quickAdd(hub: Hub, space: Space, kind: Exclude<Kind, 'document'>, f: Fields, id: string, now: number = Date.now()): string | null {
  switch (kind) {
    case 'task':
      return key(errors.task, hub.tasks.add(space, { title: f.text, due: f.due || null }, id, []));
    case 'chore': {
      const every = Number(f.every);
      return key(errors.task, hub.tasks.add(space, { title: f.text, repeat: { kind: repeatKinds[0], every_days: every } }, id, []));
    }
    case 'event':
      return key(errors.event, hub.calendar.add(space, { title: f.text, color: entryColors[0], day: f.day }, id));
    case 'note':
      return key(errors.note, hub.notes.add(space, { text: f.text }, id, now));
    case 'recipe':
      return key(errors.recipe, hub.recipes.add(space, { title: f.text, ingredient_groups: [], step_groups: [], tags: [] }, id, now));
    case 'shopping': {
      const amount = quantity(f.amount);
      if (amount === false) return errors.shopping.amount;
      return key(errors.shopping, hub.shoppingItems.add(space, f.where, { name: f.text, amount }, id));
    }
    case 'meal': {
      const servings = Number(f.servings);
      if (!isDay(f.day)) return errors.meal.day;
      return key(errors.meal, hub.meals.add(space, f.where, f.day, f.slot, f.recipe, servings, id));
    }
    case 'expense':
      return key(errors.money, hub.expenses.add(space, { amount: f.amount, day: f.day, note: f.text, categoryRow: f.where || null }, id));
    case 'receipt':
      return key(errors.receipt, hub.receipts.add(space, { shop: f.text, day: f.day, total: f.amount, items: [] }, id));
  }
}
