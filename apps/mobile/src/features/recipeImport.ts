// Importing a recipe from a web link (#26). The server loads the page and
// reads it in a background job; this file asks for the job and waits for it.
// Nothing is saved here: the result is a draft that the person reviews in the
// recipe form, and saving is the ordinary save of a recipe.

import type { ImportFailure, ImportJob, ImportStep } from '../api/client';
import type { RecipeFields } from './recipes';

/** How long to wait between two looks at the job, and for how long in all. */
export const POLL_MS = 1500;
export const GIVE_UP_MS = 4 * 60 * 1000;

/** The most characters of a link the server takes. */
export const MAX_URL_CHARS = 2000;

export type ImportOutcome =
  | { draft: RecipeFields; aiUsed: boolean }
  | { failure: ImportFailure | 'network' | 'timeout' };

/** The link as the server will get it, or null when it is not a web address. */
export function webAddress(text: string): string | null {
  const url = text.trim();
  if (!url || url.length > MAX_URL_CHARS || /\s/.test(url)) return null;
  const m = /^https?:\/\/([^/?#]+)/i.exec(url);
  if (!m || m[1].includes('@')) return null;
  return url;
}

/** The text key that says what a running job is doing. */
export const stepKey = (step: ImportStep): string => `import-step-${step}`;

/** The text key that says why an import failed. */
export const failureKey = (failure: ImportFailure | 'network' | 'timeout' | string): string =>
  `import-failure-${failure}`;

/** What a person should look at before saving a draft. */
export interface ImportNotes {
  /** Ingredients that have no amount: the page did not give one, and nothing is guessed. */
  missingAmounts: number;
  /** An AI wrote part of the draft. */
  aiUsed: boolean;
  /** The nutrition values are an AI's estimate. */
  estimatedNutrition: boolean;
}

export const hasAmount = (amount: number | string | null | undefined): boolean =>
  amount !== null && amount !== undefined && String(amount).trim() !== '';

export function notes(fields: RecipeFields, aiUsed: boolean): ImportNotes {
  return {
    missingAmounts: fields.ingredient_groups.reduce(
      (n, g) => n + g.ingredients.filter((i) => i.name.trim() && !hasAmount(i.amount)).length,
      0,
    ),
    aiUsed,
    estimatedNutrition: !!fields.nutrition?.estimated,
  };
}

interface Remote {
  start: (url: string, language: string) => Promise<ImportJob>;
  job: (id: number) => Promise<ImportJob>;
}

/**
 * Starts an import and waits for it to end, telling `onStep` where it is. The
 * wait is for the server's job, which goes on if the app stops looking.
 */
export async function runImport(
  url: string,
  language: string,
  remote: Remote,
  onStep: (step: ImportStep) => void,
  sleep: (ms: number) => Promise<void> = (ms) => new Promise((r) => setTimeout(r, ms)),
  now: () => number = Date.now,
): Promise<ImportOutcome> {
  let job: ImportJob;
  try {
    job = await remote.start(url, language);
  } catch {
    return { failure: 'network' };
  }
  const started = now();
  let failures = 0;
  for (;;) {
    if (job.status === 'done' && job.draft) return { draft: job.draft.recipe, aiUsed: job.draft.ai_used };
    if (job.status === 'done' || job.status === 'failed') return { failure: job.failure ?? 'fetch_failed' };
    onStep(job.step);
    if (now() - started > GIVE_UP_MS) return { failure: 'timeout' };
    await sleep(POLL_MS);
    try {
      job = await remote.job(job.id);
      failures = 0;
    } catch {
      // A moment without a connection is not the end of the job.
      if (++failures >= 3) return { failure: 'network' };
    }
  }
}
