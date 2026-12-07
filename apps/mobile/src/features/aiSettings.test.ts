import { describe, expect, it } from 'vitest';

import type { AiPreset } from '../api/client';
import { choose, complete, needsKey, sameSettings, toDraft, toSettings } from './aiSettings';

const presets: AiPreset[] = [
  { provider: 'openrouter', base_url: 'https://openrouter.ai/api/v1', model: 'openai/gpt-4o-mini', needs_key: true },
  { provider: 'custom', needs_key: false },
];
const none = { provider: 'none' as const, baseUrl: '', model: '' };

describe('choose', () => {
  it('fills in a provider’s defaults and takes them out again', () => {
    const router = choose(none, 'openrouter', presets);
    expect(router).toEqual({ provider: 'openrouter', baseUrl: 'https://openrouter.ai/api/v1', model: 'openai/gpt-4o-mini' });
    expect(choose(router, 'custom', presets)).toEqual({ provider: 'custom', baseUrl: '', model: '' });
    expect(choose(router, 'none', presets)).toEqual(none);
  });
  it('keeps what the admin wrote', () => {
    const own = { provider: 'openrouter' as const, baseUrl: 'https://proxy.lan/v1', model: 'mine' };
    expect(choose(own, 'custom', presets)).toEqual({ provider: 'custom', baseUrl: 'https://proxy.lan/v1', model: 'mine' });
    expect(choose({ ...none, provider: 'custom', baseUrl: 'http://litellm:4000/v1' }, 'openrouter', presets).baseUrl).toBe('http://litellm:4000/v1');
  });
});

describe('settings', () => {
  it('turns the form into what the server takes', () => {
    expect(toSettings({ provider: 'custom', baseUrl: ' http://x/v1 ', model: '' })).toEqual({ provider: 'custom', base_url: 'http://x/v1', model: null });
    expect(toSettings({ provider: 'none', baseUrl: 'junk', model: 'junk' })).toEqual({ provider: 'none' });
    expect(toDraft({ provider: 'custom', base_url: 'http://x/v1' })).toEqual({ provider: 'custom', baseUrl: 'http://x/v1', model: '' });
  });
  it('knows when a job could work and whether it needs a key', () => {
    expect(complete(none, presets)).toBe(true);
    expect(complete({ provider: 'openrouter', baseUrl: '', model: '' }, presets)).toBe(true);
    expect(complete({ provider: 'custom', baseUrl: 'http://x', model: '' }, presets)).toBe(false);
    expect(needsKey('openrouter', presets)).toBe(true);
    expect(needsKey('custom', presets)).toBe(false);
    expect(sameSettings(none, { ...none, baseUrl: ' ' })).toBe(true);
  });
});
