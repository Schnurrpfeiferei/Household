// The admin's AI settings (#26): one provider, address, model and key per job.
// A provider only fills in defaults; every value stays the admin's to change.

import type { AiJob, AiJobSettings, AiPreset, AiProvider } from '../api/client';

export const JOBS: AiJob[] = ['parsing', 'vision', 'transcription'];

/** What the form holds for one job: text fields, as they are typed. */
export interface AiDraft {
  provider: AiProvider;
  baseUrl: string;
  model: string;
}

export const toDraft = (settings: AiJobSettings): AiDraft => ({
  provider: settings.provider,
  baseUrl: settings.base_url ?? '',
  model: settings.model ?? '',
});

export const toSettings = (draft: AiDraft): AiJobSettings =>
  draft.provider === 'none'
    ? { provider: 'none' }
    : { provider: draft.provider, base_url: draft.baseUrl.trim() || null, model: draft.model.trim() || null };

const presetOf = (presets: AiPreset[], provider: AiProvider): AiPreset | undefined =>
  presets.find((p) => p.provider === provider);

/**
 * Chooses a provider. A value that is empty, or still the old provider's
 * default, becomes the new provider's default; a value the admin wrote stays.
 */
export function choose(draft: AiDraft, provider: AiProvider, presets: AiPreset[]): AiDraft {
  const before = presetOf(presets, draft.provider);
  const after = presetOf(presets, provider);
  const swap = (value: string, was: string | null | undefined, now: string | null | undefined) =>
    value.trim() === '' || value === (was ?? '') ? (now ?? '') : value;
  return {
    provider,
    baseUrl: swap(draft.baseUrl, before?.base_url, after?.base_url),
    model: swap(draft.model, before?.model, after?.model),
  };
}

/** Whether the draft could work: an address and a model (the provider's own count). */
export function complete(draft: AiDraft, presets: AiPreset[]): boolean {
  if (draft.provider === 'none') return true;
  const preset = presetOf(presets, draft.provider);
  return !!(draft.baseUrl.trim() || preset?.base_url) && !!(draft.model.trim() || preset?.model);
}

export const needsKey = (provider: AiProvider, presets: AiPreset[]): boolean => !!presetOf(presets, provider)?.needs_key;

export const sameSettings = (a: AiDraft, b: AiDraft): boolean =>
  a.provider === b.provider && a.baseUrl.trim() === b.baseUrl.trim() && a.model.trim() === b.model.trim();
