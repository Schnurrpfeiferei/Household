import { describe, expect, it } from 'vitest';

import type { ImportJob } from '../api/client';
import { failureKey, notes, photoProblem, runImport, stepKey, textProblem, waitForImport, webAddress } from './recipeImport';
import type { RecipeFields } from './recipes';

const recipe = (over: Partial<RecipeFields> = {}): RecipeFields => ({
  title: 'Soup',
  ingredient_groups: [{ name: null, ingredients: [{ name: 'water', amount: 1, unit: 'l' }, { name: 'salt' }, { name: ' ', amount: null }] }],
  step_groups: [{ name: null, steps: ['Boil.'] }],
  tags: [],
  ...over,
});

const job = (over: Partial<ImportJob>): ImportJob => ({ id: 1, kind: 'recipe_url', status: 'queued', step: 'queued', ...over });

describe('webAddress', () => {
  it('takes http and https links', () => {
    expect(webAddress(' https://example.com/r?x=1 ')).toBe('https://example.com/r?x=1');
    expect(webAddress('HTTP://example.com')).toBe('HTTP://example.com');
  });
  it('refuses everything else', () => {
    for (const bad of ['', 'example.com', 'ftp://example.com', 'javascript:alert(1)', 'https://', 'https://u:p@example.com/', 'https://a b.c', 'file:///etc/passwd']) {
      expect(webAddress(bad), bad).toBeNull();
    }
    expect(webAddress(`https://example.com/${'a'.repeat(2000)}`)).toBeNull();
  });
});

describe('notes', () => {
  it('counts the ingredients without an amount and ignores empty rows', () => {
    expect(notes(recipe(), false)).toEqual({ missingAmounts: 1, aiUsed: false, estimatedNutrition: false, source: 'page' });
  });
  it('says when the nutrition is an estimate', () => {
    expect(notes(recipe({ nutrition: { calories: 90, estimated: true } }), true)).toEqual({ missingAmounts: 1, aiUsed: true, estimatedNutrition: true, source: 'page' });
  });
});

describe('keys', () => {
  it('names the texts', () => {
    expect(stepKey('asking_ai')).toBe('import-step-asking_ai');
    expect(failureKey('address_not_allowed')).toBe('import-failure-address_not_allowed');
  });
});

describe('runImport', () => {
  const fast = async () => {};
  it('waits for the job and reports its steps', async () => {
    const steps: string[] = [];
    const sequence = [job({ step: 'fetching', status: 'running' }), job({ step: 'reading', status: 'running' }), job({ status: 'done', step: 'done', draft: { recipe: recipe(), ai_used: true } })];
    const outcome = await runImport(
      'https://example.com/r',
      'de',
      { start: async () => job({}), job: async () => sequence.shift()! },
      (s) => steps.push(s),
      fast,
    );
    expect(outcome).toEqual({ draft: recipe(), aiUsed: true });
    expect(steps).toEqual(['queued', 'fetching', 'reading']);
  });
  it('sends the link and the app language', async () => {
    let sent: [string, string] | null = null;
    await runImport('https://example.com/r', 'es', { start: async (u, l) => ((sent = [u, l]), job({ status: 'failed', failure: 'no_recipe' })), job: async () => job({}) }, () => {}, fast);
    expect(sent).toEqual(['https://example.com/r', 'es']);
  });
  it('reports why a job failed', async () => {
    const outcome = await runImport('x', 'en', { start: async () => job({ status: 'failed', failure: 'ai_not_set_up' }), job: async () => job({}) }, () => {}, fast);
    expect(outcome).toEqual({ failure: 'ai_not_set_up' });
  });
  it('survives a short loss of connection but not a long one', async () => {
    let calls = 0;
    const flaky = {
      start: async () => job({ status: 'running' }),
      job: async () => {
        if (++calls <= 2) throw new Error('offline');
        return job({ status: 'done', step: 'done', draft: { recipe: recipe(), ai_used: false } });
      },
    };
    expect(await runImport('x', 'en', flaky, () => {}, fast)).toEqual({ draft: recipe(), aiUsed: false });
    const dead = { start: async () => job({ status: 'running' }), job: async (): Promise<ImportJob> => { throw new Error('offline'); } };
    expect(await runImport('x', 'en', dead, () => {}, fast)).toEqual({ failure: 'network' });
    expect(await runImport('x', 'en', { start: async () => { throw new Error('offline'); }, job: dead.job }, () => {}, fast)).toEqual({ failure: 'network' });
  });
  it('gives up after a while', async () => {
    let t = 0;
    const outcome = await runImport('x', 'en', { start: async () => job({ status: 'running' }), job: async () => job({ status: 'running' }) }, () => {}, async () => void (t += 60_000), () => t);
    expect(outcome).toEqual({ failure: 'timeout' });
  });
});

describe('text and photos', () => {
  it('refuses empty or too long text before asking for a job', () => {
    expect(textProblem('  ')).toBe('empty_text');
    expect(textProblem('ä'.repeat(20_000))).toBeNull();
    expect(textProblem('ä'.repeat(20_001))).toBe('import_text_too_long');
  });
  it('refuses other types and large pictures before sending', () => {
    expect(photoProblem('image/jpeg', 10)).toBeNull();
    expect(photoProblem('IMAGE/WEBP; x=1', 10)).toBeNull();
    expect(photoProblem('image/gif', 10 * 1024 * 1024)).toBeNull();
    expect(photoProblem('image/gif', 10 * 1024 * 1024 + 1)).toBe('file_too_large');
    expect(photoProblem('application/pdf', 10)).toBe('file_type_not_allowed');
    expect(photoProblem('', 10)).toBe('file_type_not_allowed');
  });
  it('remembers what the notes are about', () => {
    expect(notes(recipe(), true, 'photo').source).toBe('photo');
  });
  it('tells the server refusals apart from a missing connection', async () => {
    const refused = (code: string) => async (): Promise<ImportJob> => { throw Object.assign(new Error(code), { code }); };
    const never = async (): Promise<ImportJob> => job({});
    expect(await waitForImport(refused('file_too_large'), never, () => {}, async () => {})).toEqual({ failure: 'file_too_large' });
    expect(await waitForImport(refused('import_text_too_long'), never, () => {}, async () => {})).toEqual({ failure: 'import_text_too_long' });
    expect(await waitForImport(refused('unknown'), never, () => {}, async () => {})).toEqual({ failure: 'network' });
  });
});
