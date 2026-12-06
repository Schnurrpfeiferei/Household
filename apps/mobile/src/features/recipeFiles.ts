// Taking recipes out of the app and bringing them in: JSON (a full backup),
// Markdown (to read) and schema.org Recipe (what other tools understand).
// Only text is handled here; the platform's file pickers and share dialogs are
// in `platform/files.ts`.

import de from '../i18n/locales/de.json';
import en from '../i18n/locales/en.json';
import es from '../i18n/locales/es.json';
import fr from '../i18n/locales/fr.json';
import it from '../i18n/locales/it.json';
import {
  TAGS,
  UNITS,
  formatAmount,
  parseAmount,
  tidy,
  totalMinutes,
  type Ingredient,
  type IngredientGroup,
  type Recipe,
  type RecipeFields,
  type StepGroup,
} from './recipes';

export const FORMAT = 'household-recipes';
export const VERSION = 1;

export type ExportFormat = 'json' | 'markdown' | 'schema';

// --- Fitting spellings to the fixed lists ---

const squash = (text: string) => text.toLowerCase().normalize('NFD').replace(/[̀-ͯ]/g, '').replace(/[^a-z0-9]/g, '');

function spellings(prefix: string, keys: readonly string[], extra: Record<string, string[]>): Map<string, string> {
  const map = new Map<string, string>();
  for (const key of keys) {
    map.set(squash(key), key);
    for (const catalog of [en, de, es, fr, it] as Record<string, string>[]) {
      const label = catalog[`${prefix}-${key}`];
      if (label) map.set(squash(label), key);
    }
    for (const word of extra[key] ?? []) map.set(squash(word), key);
  }
  return map;
}

const UNIT_WORDS: Record<string, string[]> = {
  g: ['gram', 'grams', 'gramm', 'gr', 'grammes'],
  kg: ['kilo', 'kilos', 'kilogram', 'kilograms', 'kilogramm'],
  oz: ['ounce', 'ounces', 'unze', 'unzen'],
  lb: ['lbs', 'pound', 'pounds', 'pfund'],
  ml: ['milliliter', 'millilitre', 'milliliters', 'millilitres', 'millilitro'],
  l: ['liter', 'litre', 'liters', 'litres', 'litro', 'litros'],
  fl_oz: ['floz', 'fluidounce', 'fluidounces'],
  cup: ['cups', 'tasse', 'tassen', 'taza', 'tazas', 'tazze', 'c'],
  tsp: ['teaspoon', 'teaspoons', 'tl', 'teeloffel', 'cdta', 'cucchiaino', 'cuillereacafe', 'cac'],
  tbsp: ['tablespoon', 'tablespoons', 'el', 'essloffel', 'cda', 'cucchiaio', 'cuillereasoupe', 'cas'],
  piece: ['pieces', 'pc', 'pcs', 'stuck', 'stucke', 'unidad', 'unidades', 'piece', 'pezzo', 'pezzi', 'piece', 'pieces'],
  pinch: ['pinches', 'prise', 'prisen', 'pizca', 'pincee', 'pizzico'],
  clove: ['cloves', 'zehe', 'zehen', 'diente', 'dientes', 'gousse', 'gousses', 'spicchio', 'spicchi'],
  slice: ['slices', 'scheibe', 'scheiben', 'rodaja', 'rodajas', 'tranche', 'tranches', 'fetta', 'fette'],
  can: ['cans', 'tin', 'tins', 'dose', 'dosen', 'lata', 'latas', 'boite', 'boites', 'lattina', 'lattine'],
  pack: ['packs', 'package', 'packages', 'packet', 'packung', 'packungen', 'paquete', 'paquetes', 'paquet', 'paquets', 'confezione', 'confezioni'],
  bunch: ['bunches', 'bund', 'bunde', 'manojo', 'manojos', 'botte', 'bottes', 'mazzetto', 'mazzetti'],
};

const unitMap = spellings('unit', UNITS, UNIT_WORDS);
const tagMap = spellings('tag', TAGS, {
  main: ['maincourse', 'mainmeal', 'entree', 'dinner', 'mains'],
  starter: ['appetizer', 'appetiser', 'appetizers', 'starters'],
  dessert: ['desserts', 'sweet'],
  soup: ['soups'],
  salad: ['salads'],
  drink: ['drinks', 'beverage', 'beverages'],
  baking: ['bakery', 'bakedgoods'],
  vegetarian: ['veggie'],
  gluten_free: ['glutenfree', 'sansgluten'],
  dairy_free: ['dairyfree', 'lactosefree', 'lactosefrei'],
  breakfast: ['brunch'],
  midday: ['lunch', 'noon', 'mittagessen'],
  snack: ['snacks'],
});

/** The unit key for a spelling, or null when it is not one we know. */
export const fitUnit = (text: string | null | undefined): string | null => (text ? (unitMap.get(squash(text)) ?? null) : null);

/** The tag key for a spelling, or null when it is not one we know. */
export const fitTag = (text: string): string | null => tagMap.get(squash(text)) ?? null;

// --- Reading: one recipe from whatever the file holds ---

const asText = (v: unknown): string | null => (typeof v === 'string' && v.trim() ? v.trim() : typeof v === 'number' ? String(v) : null);
const asNumber = (v: unknown): number | null => (typeof v === 'number' && Number.isFinite(v) ? v : null);

/** The recipe a plain-JSON object of our own format holds, with spellings fitted. Null when it has no title. */
function fromOwn(raw: Record<string, unknown>): RecipeFields | null {
  const title = asText(raw.title);
  if (!title) return null;
  const arr = (v: unknown): unknown[] => (Array.isArray(v) ? v : []);
  const ingredient_groups: IngredientGroup[] = arr(raw.ingredient_groups).map((g) => {
    const group = (g ?? {}) as Record<string, unknown>;
    return {
      name: asText(group.name),
      ingredients: arr(group.ingredients).flatMap((i): Ingredient[] => {
        const row = (i ?? {}) as Record<string, unknown>;
        const name = asText(row.name);
        if (!name) return [];
        const given = asText(row.unit);
        const unit = fitUnit(given);
        // A unit we do not know goes into the note, so that nothing is lost.
        const note = [asText(row.note), given && !unit ? given : null].filter(Boolean).join(', ') || null;
        return [{ name, amount: asNumber(row.amount), unit, note }];
      }),
    };
  });
  const step_groups: StepGroup[] = arr(raw.step_groups).map((g) => {
    const group = (g ?? {}) as Record<string, unknown>;
    return { name: asText(group.name), steps: arr(group.steps).map(asText).filter((s): s is string => !!s) };
  });
  const tags = [...new Set(arr(raw.tags).map(asText).map((t) => (t ? fitTag(t) : null)).filter((t): t is string => !!t))];
  const nutrition = raw.nutrition && typeof raw.nutrition === 'object' ? (raw.nutrition as RecipeFields['nutrition']) : null;
  return {
    title,
    description: asText(raw.description),
    servings: asNumber(raw.servings),
    prep_minutes: asNumber(raw.prep_minutes),
    cook_minutes: asNumber(raw.cook_minutes),
    ingredient_groups,
    step_groups,
    tags: dropExtraMeals(tags),
    nutrition,
    source: asText(raw.source),
  };
}

const MEAL_KEYS = ['breakfast', 'midday', 'afternoon', 'snack'];
/** A recipe has at most one meal tag; the first one stays. */
const dropExtraMeals = (tags: string[]): string[] => {
  let seen = false;
  return tags.filter((t) => (MEAL_KEYS.includes(t) ? (seen ? false : (seen = true)) : true));
};

/** Minutes of an ISO 8601 duration such as `PT1H30M`; null when it is not one. */
export function parseDuration(text: unknown): number | null {
  const m = typeof text === 'string' ? /^P(?:(\d+)D)?(?:T(?:(\d+)H)?(?:(\d+)M)?(?:\d+S)?)?$/i.exec(text.trim()) : null;
  if (!m) return null;
  const minutes = Number(m[1] ?? 0) * 1440 + Number(m[2] ?? 0) * 60 + Number(m[3] ?? 0);
  return minutes > 0 ? minutes : null;
}

const duration = (minutes: number | null | undefined): string | undefined => {
  if (!minutes) return undefined;
  const h = Math.floor(minutes / 60);
  return `PT${h ? `${h}H` : ''}${minutes % 60 ? `${minutes % 60}M` : ''}`;
};

/** Splits "500 g flour" into amount, unit and name; an amount or unit that is not there stays empty. */
export function parseIngredientLine(line: string): Ingredient {
  const text = line.trim().replace(/\s+/g, ' ');
  const m = /^((?:\d+\s)?\d+(?:[./]\d+)?)\s*(.*)$/.exec(text);
  if (!m) return { name: text };
  // "1 1/2" is a mixed number; our own format has no such amount, so add it up.
  const parts = m[1].split(' ');
  const parsed = parts.map((p) => parseAmount(p));
  if (parsed.some((p) => 'invalid' in p)) return { name: text };
  const amount = parsed.reduce((n, p) => n + ('amount' in p ? (p.amount ?? 0) : 0), 0);
  const rest = m[2];
  const [first, ...others] = rest.split(' ');
  const unit = fitUnit(first.replace(/[.,]$/, ''));
  const name = (unit ? others.join(' ') : rest).replace(/^of\s+/i, '').trim();
  return name ? { name, amount: amount > 0 ? amount : null, unit } : { name: text };
}

const stripHtml = (s: string) => s.replace(/<[^>]*>/g, ' ').replace(/\s+/g, ' ').trim();

/** The steps of schema.org `recipeInstructions`, which come as text, steps or sections of steps. */
function instructions(v: unknown): StepGroup[] {
  const items = Array.isArray(v) ? v : v == null ? [] : [v];
  const groups: StepGroup[] = [];
  let loose: string[] = [];
  const flush = () => {
    if (loose.length) groups.push({ name: null, steps: loose });
    loose = [];
  };
  for (const item of items) {
    if (typeof item === 'string') {
      loose.push(...item.split(/\n+/).map(stripHtml).filter(Boolean));
    } else if (item && typeof item === 'object') {
      const o = item as Record<string, unknown>;
      if (o['@type'] === 'HowToSection' || Array.isArray(o.itemListElement)) {
        flush();
        groups.push({ name: asText(o.name), steps: instructions(o.itemListElement).flatMap((g) => g.steps) });
      } else {
        const text = asText(o.text) ?? asText(o.name);
        if (text) loose.push(stripHtml(text));
      }
    }
  }
  flush();
  return groups;
}

function number(text: unknown): number | null {
  const m = typeof text === 'string' ? /[\d.]+/.exec(text) : typeof text === 'number' ? [String(text)] : null;
  const n = m ? Number(m[0]) : NaN;
  return Number.isFinite(n) && n >= 0 ? n : null;
}

/** A recipe from a schema.org object of type Recipe. */
function fromSchema(raw: Record<string, unknown>): RecipeFields | null {
  const title = asText(raw.name);
  if (!title) return null;
  const yieldText = Array.isArray(raw.recipeYield) ? raw.recipeYield[0] : raw.recipeYield;
  const servingsMatch = /\d+/.exec(String(yieldText ?? ''));
  const keywords = typeof raw.keywords === 'string' ? raw.keywords.split(',') : Array.isArray(raw.keywords) ? raw.keywords : [];
  const category = Array.isArray(raw.recipeCategory) ? raw.recipeCategory : raw.recipeCategory ? [raw.recipeCategory] : [];
  const cuisine = Array.isArray(raw.recipeCuisine) ? raw.recipeCuisine : raw.recipeCuisine ? [raw.recipeCuisine] : [];
  const tags = dropExtraMeals(
    [...new Set([...keywords, ...category, ...cuisine].map(asText).map((t) => (t ? fitTag(t) : null)).filter((t): t is string => !!t))],
  );
  const n = (raw.nutrition ?? {}) as Record<string, unknown>;
  const nutrition = {
    calories: number(n.calories),
    protein: number(n.proteinContent),
    carbs: number(n.carbohydrateContent),
    fat: number(n.fatContent),
    fiber: number(n.fiberContent),
    sugar: number(n.sugarContent),
  };
  const author = raw.author && typeof raw.author === 'object' ? asText((raw.author as Record<string, unknown>).name) : asText(raw.author);
  const lines = (Array.isArray(raw.recipeIngredient) ? raw.recipeIngredient : []).map(asText).filter((s): s is string => !!s);
  return {
    title,
    description: asText(raw.description) ? stripHtml(String(raw.description)) : null,
    servings: servingsMatch ? Number(servingsMatch[0]) : null,
    prep_minutes: parseDuration(raw.prepTime),
    cook_minutes: parseDuration(raw.cookTime),
    ingredient_groups: [{ name: null, ingredients: lines.map(parseIngredientLine) }],
    step_groups: instructions(raw.recipeInstructions),
    tags,
    nutrition: Object.values(nutrition).some((v) => v !== null) ? nutrition : null,
    source: asText(raw.url) ?? asText(raw.mainEntityOfPage) ?? author,
  };
}

const isSchemaRecipe = (o: Record<string, unknown>) => [o['@type']].flat().includes('Recipe');

/** Every schema.org Recipe in a parsed value: one, a list, or an `@graph`. */
function findSchemaRecipes(v: unknown): Record<string, unknown>[] {
  if (Array.isArray(v)) return v.flatMap(findSchemaRecipes);
  if (v && typeof v === 'object') {
    const o = v as Record<string, unknown>;
    if (isSchemaRecipe(o)) return [o];
    if (Array.isArray(o['@graph'])) return findSchemaRecipes(o['@graph']);
  }
  return [];
}

export type ParseResult = { recipes: (RecipeFields | null)[] } | { error: 'unreadable' | 'unknown-format' | 'empty' };

/** What a file holds: recipes in our JSON format or schema.org; `null` entries could not be made into a recipe. */
export function parseFile(text: string): ParseResult {
  let value: unknown;
  try {
    value = JSON.parse(text.replace(/^﻿/, ''));
  } catch {
    return { error: 'unreadable' };
  }
  if (value && typeof value === 'object' && !Array.isArray(value) && (value as Record<string, unknown>).format === FORMAT) {
    const list = (value as Record<string, unknown>).recipes;
    if (!Array.isArray(list)) return { error: 'unknown-format' };
    if (list.length === 0) return { error: 'empty' };
    return { recipes: list.map((r) => (r && typeof r === 'object' ? fromOwn(r as Record<string, unknown>) : null)) };
  }
  const found = findSchemaRecipes(value);
  if (found.length === 0) return { error: 'unknown-format' };
  return { recipes: found.map(fromSchema) };
}

// --- Same recipe? ---

/** What makes two recipes the same: the title and the ingredients, ignoring case, spaces and order. */
export function identity(r: RecipeFields): string {
  const names = r.ingredient_groups.flatMap((g) => g.ingredients.map((i) => squash(i.name))).sort();
  return `${squash(r.title)}|${names.join(',')}`;
}

export interface ImportPlan {
  add: RecipeFields[];
  /** Already in the space, or twice in the file. */
  duplicates: number;
  /** Could not be made into a recipe the server accepts. */
  invalid: number;
}

/** Which recipes of a file to add to a space that already has `existing`. Nothing is added twice. */
export function plan(recipes: (RecipeFields | null)[], existing: RecipeFields[]): ImportPlan {
  const seen = new Set(existing.map(identity));
  const result: ImportPlan = { add: [], duplicates: 0, invalid: 0 };
  for (const raw of recipes) {
    const checked = raw ? tidy(raw) : null;
    if (!checked || !('fields' in checked)) {
      result.invalid += 1;
      continue;
    }
    const key = identity(checked.fields);
    if (seen.has(key)) {
      result.duplicates += 1;
      continue;
    }
    seen.add(key);
    result.add.push(checked.fields);
  }
  return result;
}

// --- Writing ---

const plain = (r: RecipeFields): RecipeFields => ({
  title: r.title,
  description: r.description ?? null,
  servings: r.servings ?? null,
  prep_minutes: r.prep_minutes ?? null,
  cook_minutes: r.cook_minutes ?? null,
  ingredient_groups: r.ingredient_groups,
  step_groups: r.step_groups,
  tags: r.tags,
  nutrition: r.nutrition ?? null,
  source: r.source ?? null,
});

export const toJson = (recipes: RecipeFields[]): string =>
  JSON.stringify({ format: FORMAT, version: VERSION, recipes: recipes.map(plain) }, null, 2);

export function toSchema(recipes: RecipeFields[]): string {
  const one = (r: RecipeFields) => {
    const n = r.nutrition;
    return {
      '@context': 'https://schema.org',
      '@type': 'Recipe',
      name: r.title,
      ...(r.description ? { description: r.description } : {}),
      ...(r.servings ? { recipeYield: String(r.servings) } : {}),
      ...(r.prep_minutes ? { prepTime: duration(r.prep_minutes) } : {}),
      ...(r.cook_minutes ? { cookTime: duration(r.cook_minutes) } : {}),
      ...(totalMinutes(r) ? { totalTime: duration(totalMinutes(r)) } : {}),
      recipeIngredient: r.ingredient_groups.flatMap((g) =>
        g.ingredients.map((i) => [i.amount != null ? formatAmount(i.amount) : null, i.unit, i.name].filter(Boolean).join(' ') + (i.note ? ` (${i.note})` : '')),
      ),
      recipeInstructions: r.step_groups.some((g) => g.name)
        ? r.step_groups.map((g) => ({ '@type': 'HowToSection', name: g.name ?? '', itemListElement: g.steps.map((text) => ({ '@type': 'HowToStep', text })) }))
        : r.step_groups.flatMap((g) => g.steps).map((text) => ({ '@type': 'HowToStep', text })),
      ...(r.tags.length ? { keywords: r.tags.join(', ') } : {}),
      ...(n
        ? {
            nutrition: {
              '@type': 'NutritionInformation',
              ...(n.calories != null ? { calories: `${n.calories} kcal` } : {}),
              ...(n.protein != null ? { proteinContent: `${n.protein} g` } : {}),
              ...(n.carbs != null ? { carbohydrateContent: `${n.carbs} g` } : {}),
              ...(n.fat != null ? { fatContent: `${n.fat} g` } : {}),
              ...(n.fiber != null ? { fiberContent: `${n.fiber} g` } : {}),
              ...(n.sugar != null ? { sugarContent: `${n.sugar} g` } : {}),
            },
          }
        : {}),
      ...(r.source ? { url: r.source } : {}),
    };
  };
  return JSON.stringify(recipes.length === 1 ? one(recipes[0]) : recipes.map(one), null, 2);
}

export function toMarkdown(recipes: RecipeFields[]): string {
  return recipes
    .map((r) => {
      const out = [`# ${r.title}`, ''];
      if (r.description) out.push(r.description, '');
      const facts = [
        r.servings != null ? `Servings: ${r.servings}` : null,
        r.prep_minutes != null ? `Preparation: ${r.prep_minutes} min` : null,
        r.cook_minutes != null ? `Cooking: ${r.cook_minutes} min` : null,
      ].filter(Boolean);
      if (facts.length) out.push(facts.join(' · '), '');
      if (r.tags.length) out.push(`Tags: ${r.tags.join(', ')}`, '');
      out.push('## Ingredients', '');
      for (const g of r.ingredient_groups) {
        if (g.name) out.push(`### ${g.name}`, '');
        for (const i of g.ingredients) {
          out.push(`- ${[i.amount != null ? formatAmount(i.amount) : null, i.unit, i.name].filter(Boolean).join(' ')}${i.note ? ` (${i.note})` : ''}`);
        }
        out.push('');
      }
      out.push('## Steps', '');
      let n = 1;
      for (const g of r.step_groups) {
        if (g.name) out.push(`### ${g.name}`, '');
        for (const s of g.steps) out.push(`${n++}. ${s}`);
        out.push('');
      }
      if (r.nutrition) {
        const parts = Object.entries(r.nutrition).filter(([, v]) => v != null).map(([k, v]) => `${k}: ${v}`);
        if (parts.length) out.push('## Nutrition per serving', '', parts.join(' · '), '');
      }
      if (r.source) out.push(`Source: ${r.source}`, '');
      return out.join('\n').trimEnd() + '\n';
    })
    .join('\n---\n\n');
}

/** The text and file details for an export. */
export function exportFile(recipes: Recipe[] | RecipeFields[], format: ExportFormat): { name: string; mime: string; text: string } {
  const list = recipes as RecipeFields[];
  const base = list.length === 1 ? list[0].title.replace(/[^\p{L}\p{N}]+/gu, '-').replace(/^-|-$/g, '').toLowerCase() || 'recipe' : 'recipes';
  if (format === 'markdown') return { name: `${base}.md`, mime: 'text/markdown', text: toMarkdown(list) };
  if (format === 'schema') return { name: `${base}.schema.json`, mime: 'application/ld+json', text: toSchema(list) };
  return { name: `${base}.json`, mime: 'application/json', text: toJson(list) };
}
