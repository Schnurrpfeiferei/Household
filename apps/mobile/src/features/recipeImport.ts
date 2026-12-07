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

/** Failures only the app knows, and the codes of the server's own refusals. */
export type LocalFailure =
  | 'network'
  | 'timeout'
  | 'file_too_large'
  | 'file_type_not_allowed'
  | 'import_text_too_long'
  | 'empty_text'
  | 'unreadable'
  | 'unsupported_video'
  | 'invalid_url';

export type ImportOutcome = { draft: RecipeFields; aiUsed: boolean } | { failure: ImportFailure | LocalFailure };

/** What a recipe is imported from. */
export type ImportSource = 'page' | 'text' | 'photo' | 'video';

/** The most characters of pasted text, and the largest picture, as the server takes them. */
export const MAX_TEXT_CHARS = 20_000;
export const MAX_IMAGE_BYTES = 10 * 1024 * 1024;
export const IMAGE_TYPES = ['image/jpeg', 'image/png', 'image/webp', 'image/gif'];

/** Why pasted text is refused before a job is asked for, or null when it is fine. */
export function textProblem(text: string): LocalFailure | null {
  if (!text.trim()) return 'empty_text';
  return [...text].length > MAX_TEXT_CHARS ? 'import_text_too_long' : null;
}

/** Why a picture is refused before it is sent, or null when it is fine. */
export function photoProblem(type: string, size: number): LocalFailure | null {
  if (!IMAGE_TYPES.includes(type.split(';')[0].trim().toLowerCase())) return 'file_type_not_allowed';
  return size > MAX_IMAGE_BYTES ? 'file_too_large' : null;
}

/** The failure for an error of the request that asks for a job. */
function refusal(error: unknown): ImportFailure | LocalFailure {
  const code = (error as { code?: string } | null)?.code;
  if (code === 'invalid_link') return 'invalid_url';
  return code === 'file_too_large' || code === 'file_type_not_allowed' || code === 'import_text_too_long' || code === 'unsupported_video'
    ? code
    : 'network';
}

/** The link as the server will get it, or null when it is not a web address. */
export function webAddress(text: string): string | null {
  const url = text.trim();
  if (!url || url.length > MAX_URL_CHARS || /\s/.test(url)) return null;
  const m = /^https?:\/\/([^/?#]+)/i.exec(url);
  if (!m || m[1].includes('@')) return null;
  return url;
}

/** The platforms whose short videos can be imported, and their sub domains. */
export const VIDEO_HOSTS = ['youtube.com', 'youtu.be', 'instagram.com', 'tiktok.com'];

/** Whether a web address is a link to a supported video platform. */
export function isVideoLink(text: string): boolean {
  const url = webAddress(text);
  if (!url) return false;
  const host = /^https?:\/\/([^/?#:]+)/i.exec(url)?.[1]?.toLowerCase().replace(/\.$/, '');
  return !!host && VIDEO_HOSTS.some((h) => host === h || host.endsWith(`.${h}`));
}

/** The text key that says what a running job is doing. */
export const stepKey = (step: ImportStep): string => `import-step-${step}`;

/** The text key that says why an import failed. */
export const failureKey = (failure: ImportFailure | LocalFailure | string): string =>
  `import-failure-${failure}`;

/** What a person should look at before saving a draft. */
export interface ImportNotes {
  /** Ingredients that have no amount: the page did not give one, and nothing is guessed. */
  missingAmounts: number;
  /** An AI wrote part of the draft. */
  aiUsed: boolean;
  /** The nutrition values are an AI's estimate. */
  estimatedNutrition: boolean;
  /** What the recipe was read from. */
  source: ImportSource;
}

export const hasAmount = (amount: number | string | null | undefined): boolean =>
  amount !== null && amount !== undefined && String(amount).trim() !== '';

export function notes(fields: RecipeFields, aiUsed: boolean, source: ImportSource = 'page'): ImportNotes {
  return {
    missingAmounts: fields.ingredient_groups.reduce(
      (n, g) => n + g.ingredients.filter((i) => i.name.trim() && !hasAmount(i.amount)).length,
      0,
    ),
    aiUsed,
    estimatedNutrition: !!fields.nutrition?.estimated,
    source,
  };
}

interface Remote {
  start: (url: string, language: string) => Promise<ImportJob>;
  job: (id: number) => Promise<ImportJob>;
}

const nap = (ms: number) => new Promise<void>((r) => setTimeout(r, ms));

/**
 * Waits for the job that `start` asks for, telling `onStep` where it is. The
 * wait is for the server's job, which goes on if the app stops looking.
 */
export async function waitForImport(
  start: () => Promise<ImportJob>,
  job: (id: number) => Promise<ImportJob>,
  onStep: (step: ImportStep) => void,
  sleep: (ms: number) => Promise<void> = nap,
  now: () => number = Date.now,
): Promise<ImportOutcome> {
  let current: ImportJob;
  try {
    current = await start();
  } catch (error) {
    return { failure: refusal(error) };
  }
  const started = now();
  let failures = 0;
  for (;;) {
    if (current.status === 'done' && current.draft) return { draft: current.draft.recipe, aiUsed: current.draft.ai_used };
    if (current.status === 'done' || current.status === 'failed') return { failure: current.failure ?? 'fetch_failed' };
    onStep(current.step);
    if (now() - started > GIVE_UP_MS) return { failure: 'timeout' };
    await sleep(POLL_MS);
    try {
      current = await job(current.id);
      failures = 0;
    } catch {
      // A moment without a connection is not the end of the job.
      if (++failures >= 3) return { failure: 'network' };
    }
  }
}

export const runImport = (
  url: string,
  language: string,
  remote: Remote,
  onStep: (step: ImportStep) => void,
  sleep?: (ms: number) => Promise<void>,
  now?: () => number,
): Promise<ImportOutcome> => waitForImport(() => remote.start(url, language), remote.job, onStep, sleep, now);
