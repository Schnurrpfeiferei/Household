import { describe, expect, it } from 'vitest';

import manifest from '../../assets/avatar3d/export/manifest.json';
import en from '../i18n/locales/en.json';
import { GREETED_KEY, QUEST_GIVERS, lastGreeted, questGiverOf, rememberGreeted, shouldGreet, typedLength, type Memory } from './questGiver';

const memory = (): Memory & { data: Map<string, string> } => {
  const data = new Map<string, string>();
  return { data, getItem: async (k) => data.get(k) ?? null, setItem: async (k, v) => void data.set(k, v) };
};

describe('quest givers', () => {
  it('are made only of items, faces and colours the avatar has', () => {
    const ids = new Set(manifest.items.map((i) => `${i.slot}:${i.id}`));
    for (const g of QUEST_GIVERS) {
      for (const w of g.worn) expect(ids.has(`${w.slot}:${w.item}`), `${g.id} ${w.item}`).toBe(true);
      expect(ids.has(`face:${g.face}`)).toBe(true);
      expect(manifest.colors.skin.options).toContain(g.look.skin);
      expect(manifest.colors.hair.options).toContain(g.look.hair_color);
      expect(manifest.colors.underwear.options).toContain(g.look.underwear_color);
    }
  });

  it('have a name and every story in the catalog', () => {
    const texts = en as Record<string, string>;
    for (const g of QUEST_GIVERS) {
      expect(texts[`quest-giver-${g.id}-name`]).toBeTruthy();
      for (let s = 1; s <= g.stories; s++) expect(texts[`quest-giver-${g.id}-story-${s}`]).toBeTruthy();
    }
  });

  it('picks the same character and story for a day, and another character the next day', () => {
    const a = questGiverOf('2026-12-16');
    expect(questGiverOf('2026-12-16')).toEqual(a);
    expect(questGiverOf('2026-12-17').giver.id).not.toBe(a.giver.id);
    expect(a.story).toBeGreaterThanOrEqual(1);
    expect(a.story).toBeLessThanOrEqual(a.giver.stories);
    expect(a.storyKey).toBe(`quest-giver-${a.giver.id}-story-${a.story}`);
  });

  it('visits every character over a few days', () => {
    const seen = new Set(['2026-12-14', '2026-12-15', '2026-12-16', '2026-12-17'].map((d) => questGiverOf(d).giver.id));
    expect(seen.size).toBe(QUEST_GIVERS.length);
  });

  it('still picks someone for a day it cannot read', () => {
    expect(QUEST_GIVERS).toContain(questGiverOf('someday').giver);
  });
});

describe('greeting once a day', () => {
  it('greets on a new day with quests only', () => {
    expect(shouldGreet('2026-12-16', 3, null)).toBe(true);
    expect(shouldGreet('2026-12-16', 3, '2026-12-15')).toBe(true);
    expect(shouldGreet('2026-12-16', 3, '2026-12-16')).toBe(false);
    expect(shouldGreet('2026-12-16', 0, null)).toBe(false);
    expect(shouldGreet('', 3, null)).toBe(false);
  });

  it('remembers the day of the greeting', async () => {
    const m = memory();
    expect(await lastGreeted(m)).toBeNull();
    await rememberGreeted('2026-12-16', m);
    expect(m.data.get(GREETED_KEY)).toBe('2026-12-16');
    expect(await lastGreeted(m)).toBe('2026-12-16');
  });

  it('treats a broken storage as never greeted', async () => {
    const broken: Memory = { getItem: () => Promise.reject(new Error('x')), setItem: () => Promise.reject(new Error('x')) };
    expect(await lastGreeted(broken)).toBeNull();
    await expect(rememberGreeted('2026-12-16', broken)).resolves.toBeUndefined();
  });
});

describe('typing the story', () => {
  it('shows more of the text as time passes, never more than all of it', () => {
    expect(typedLength('hello', 0)).toBe(0);
    expect(typedLength('hello', 56)).toBe(2);
    expect(typedLength('hello', 10_000)).toBe(5);
  });
});
