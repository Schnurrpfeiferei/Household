import { describe, expect, it } from 'vitest';

import type { Hub } from '../data/hub';
import { personal } from '../offline/collection';
import { Calendar } from './calendar';
import { Meals, MealPlans } from './meals';
import { ExpenseCategories, Expenses } from './money';
import { Notes } from './notes';
import { emptyFields, quickAdd, KINDS } from './quickadd';
import { Receipts } from './receipts';
import { Recipes } from './recipes';
import { ShoppingItems, ShoppingLists } from './shopping';
import { Tasks } from './tasks';

const hub = () => {
  const categories = new ExpenseCategories();
  const recipes = new Recipes();
  const plans = new MealPlans();
  const lists = new ShoppingLists();
  return {
    tasks: new Tasks(),
    calendar: new Calendar(),
    notes: new Notes(),
    recipes,
    shoppingLists: lists,
    shoppingItems: new ShoppingItems(lists),
    mealPlans: plans,
    meals: new Meals(plans, recipes),
    expenseCategories: categories,
    expenses: new Expenses(categories),
    receipts: new Receipts(categories),
  };
};
const asHub = (h: ReturnType<typeof hub>) => h as unknown as Hub;
const day = '2026-12-10';
const fields = (over: Partial<ReturnType<typeof emptyFields>>) => ({ ...emptyFields(day), ...over });

describe('quick add', () => {
  it('lists every kind of the ticket', () => {
    expect([...KINDS].sort()).toEqual(['chore', 'document', 'event', 'expense', 'meal', 'note', 'receipt', 'recipe', 'shopping', 'task']);
  });
  it('makes a task, a chore, an event, a note and a recipe in the given space', () => {
    const h = hub();
    expect(quickAdd(asHub(h), personal, 'task', fields({ text: 'Call the plumber' }), 'k-task')).toBeNull();
    expect(quickAdd(asHub(h), personal, 'chore', fields({ text: 'Water plants', every: '3' }), 'k-chore')).toBeNull();
    expect(quickAdd(asHub(h), personal, 'event', fields({ text: 'Dentist' }), 'k-event')).toBeNull();
    expect(quickAdd(asHub(h), personal, 'note', fields({ text: 'Wifi code' }), 'k-note')).toBeNull();
    expect(quickAdd(asHub(h), { kind: 'household', id: 4 }, 'recipe', fields({ text: 'Soup' }), 'k-recipe')).toBeNull();
    expect(h.tasks.queued).toBe(2);
    expect(h.calendar.queued).toBe(1);
    expect(h.notes.queued).toBe(1);
    expect(h.recipes.entries()[0].data.space).toEqual({ kind: 'household', id: 4 });
  });
  it('names what is wrong and queues nothing', () => {
    const h = hub();
    expect(quickAdd(asHub(h), personal, 'task', fields({ text: ' ' }), 'k-task')).toBe('error-task-title');
    expect(quickAdd(asHub(h), personal, 'chore', fields({ text: 'x', every: '0' }), 'k-chore')).toBe('error-task-interval');
    expect(quickAdd(asHub(h), personal, 'event', fields({ text: 'x', day: 'nope' }), 'k-event')).toBe('error-entry-day');
    expect(quickAdd(asHub(h), personal, 'note', fields({ text: ' ' }), 'k-note')).toBe('error-note-empty');
    expect(quickAdd(asHub(h), personal, 'shopping', fields({ text: 'Milk', where: 'l-none' }), 'k-shopping')).toBe('error-shopping-list');
    expect(quickAdd(asHub(h), personal, 'shopping', fields({ text: 'Milk', amount: 'x' }), 'k-shopping')).toBe('error-shopping-amount');
    expect(quickAdd(asHub(h), personal, 'expense', fields({ amount: '0' }), 'k-expense')).toBe('error-money-amount');
    expect(quickAdd(asHub(h), personal, 'receipt', fields({ text: '', amount: '5' }), 'k-receipt')).toBe('receipts-error-shop');
    expect(quickAdd(asHub(h), personal, 'meal', fields({ where: 'x', recipe: 'y', day: 'nope' }), 'k-meal')).toBe('error-plan-day');
    expect(h.tasks.queued + h.calendar.queued + h.notes.queued + h.shoppingItems.queued + h.expenses.queued + h.receipts.queued + h.meals.queued).toBe(0);
  });
  it('makes a shopping line, a meal, an expense and a receipt', () => {
    const h = hub();
    h.shoppingLists.add(personal, 'Groceries', 'sl');
    h.mealPlans.add(personal, 'Week', 'mp');
    h.recipes.add(personal, { title: 'Soup', ingredient_groups: [], step_groups: [], tags: [] }, 'r', 1);
    const list = h.shoppingLists.inSpace(personal)[0].id;
    const plan = h.mealPlans.inSpace(personal)[0].id;
    const recipe = h.recipes.rows(personal, { search: '', meal: null, tags: [], sort: 'az' }, false).rows[0].id;
    expect(quickAdd(asHub(h), personal, 'shopping', fields({ text: 'Milk', amount: '2', where: list }), 'k-shopping')).toBeNull();
    expect(quickAdd(asHub(h), personal, 'meal', fields({ where: plan, recipe, slot: 'midday', servings: '3' }), 'k-meal')).toBeNull();
    expect(quickAdd(asHub(h), personal, 'expense', fields({ text: 'Bread', amount: '2,40' }), 'k-expense')).toBeNull();
    expect(quickAdd(asHub(h), personal, 'receipt', fields({ text: 'Corner shop', amount: '5' }), 'k-receipt')).toBeNull();
    expect(h.shoppingItems.queued).toBe(1);
    expect(h.meals.queued).toBe(1);
    expect(h.expenses.queued).toBe(1);
    expect(h.receipts.rows(personal, false)[0]).toMatchObject({ shop: 'Corner shop', total: 500 });
  });
});
