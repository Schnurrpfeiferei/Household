import { describe, expect, it } from 'vitest';

import { personal } from '../offline/collection';
import { addStaple, isStaple, loadPantry, removeStaple, resetPantry, stapleKey, tidyStaple } from './pantry';

describe('matching', () => {
  const staples = [{ id: 1, name: 'Salt' }];
  it('matches ignoring case and extra spaces', () => {
    expect(isStaple(staples, 'salt')).toBe(true);
    expect(isStaple(staples, '  SALT ')).toBe(true);
    expect(stapleKey('Sea   Salt')).toBe('sea salt');
  });
  it('does not match a different name', () => {
    expect(isStaple(staples, 'sea salt')).toBe(false);
    expect(isStaple([], 'salt')).toBe(false);
  });
  it('tidies a name', () => {
    expect(tidyStaple('  olive   oil ')).toBe('olive oil');
    expect(tidyStaple('   ')).toBeNull();
    expect(tidyStaple('x'.repeat(101))).toBeNull();
  });
});

describe('requests', () => {
  const calls: unknown[][] = [];
  const send = async <T,>(method: string, path: string, body?: unknown) => {
    calls.push([method, path, body]);
    return { staples: [] } as T;
  };
  it('asks for the pantry of a space in a language', async () => {
    await loadPantry(send, { kind: 'household', id: 4 }, 'de');
    await loadPantry(send, personal, 'fr');
    expect(calls[0]).toEqual(['GET', '/api/pantry?language=de&household=4', undefined]);
    expect(calls[1]).toEqual(['GET', '/api/pantry?language=fr', undefined]);
  });
  it('adds, removes and resets', async () => {
    calls.length = 0;
    await addStaple(send, { kind: 'household', id: 4 }, 'Flour', 'en');
    await removeStaple(send, 9);
    await resetPantry(send, personal, 'it');
    expect(calls).toEqual([
      ['POST', '/api/pantry', { space: { kind: 'household', id: 4 }, name: 'Flour', language: 'en' }],
      ['DELETE', '/api/pantry/9', undefined],
      ['POST', '/api/pantry/reset', { space: { kind: 'personal' }, language: 'it' }],
    ]);
  });
});
