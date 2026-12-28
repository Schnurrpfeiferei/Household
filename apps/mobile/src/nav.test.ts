import { describe, expect, it } from 'vitest';

import { back, depth, initialNav, openIn, push, replaceTop, switchTab, top } from './nav';

describe('navigation', () => {
  it('starts on Today with one screen per tab', () => {
    const s = initialNav();
    expect(s.tab).toBe('today');
    expect(top(s).name).toBe('today');
    expect(depth(s)).toBe(1);
    expect(s.opened).toEqual(['today']);
  });

  it('keeps the other tabs as they were when switching', () => {
    let s = push(initialNav(), 'library');
    s = push(s, 'notes');
    s = switchTab(s, 'money');
    expect(top(s).name).toBe('money');
    s = push(s, 'tasks');
    s = switchTab(s, 'today');
    expect(top(s).name).toBe('notes');
    expect(depth(s)).toBe(3);
    s = switchTab(s, 'money');
    expect(top(s).name).toBe('tasks');
    expect(s.opened).toEqual(['today', 'money']);
  });

  it('goes back to the screen before, not to the start', () => {
    let s = push(push(initialNav(), 'library'), 'notes');
    s = back(s)!;
    expect(top(s).name).toBe('library');
    s = back(s)!;
    expect(top(s).name).toBe('today');
    expect(back(s)).toBeNull();
  });

  it('pops to the root when the shown tab is tapped again', () => {
    const s = switchTab(push(push(initialNav(), 'library'), 'notes'), 'today');
    expect(depth(s)).toBe(1);
    expect(switchTab(s, 'today')).toBe(s);
  });

  it('gives every screen its own key', () => {
    const s = push(push(initialNav(), 'notes'), 'notes');
    const keys = s.stacks.today.map((r) => r.key);
    expect(new Set(keys).size).toBe(keys.length);
  });

  it('replaces the top screen and opens a screen in another tab', () => {
    let s = push(initialNav(), 'settings-page', { page: 'profile' });
    s = replaceTop(s, 'settings-page', { page: 'households' });
    expect(depth(s)).toBe(2);
    expect(top(s).params).toEqual({ page: 'households' });
    s = openIn(s, 'home', 'calendar');
    expect(s.tab).toBe('home');
    expect(s.stacks.home.map((r) => r.name)).toEqual(['home', 'calendar']);
    expect(s.stacks.today.length).toBe(2);
  });
});

describe('household focus', () => {
  it('hides the Money tab and the game screens, and puts Money under Us', async () => {
    const { shownTabs, moneyTab, GAME_ROUTES } = await import('./nav');
    expect(shownTabs(true)).toEqual(['today', 'kitchen', 'home']);
    expect(shownTabs(false)).toEqual(['today', 'kitchen', 'money', 'home']);
    expect(moneyTab(true)).toBe('home');
    expect(moneyTab(false)).toBe('money');
    expect(GAME_ROUTES).toContain('dungeons');
    expect(GAME_ROUTES).not.toContain('avatar');
  });
});
