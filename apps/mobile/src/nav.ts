// Navigation of the shell (#151): four tabs, each with its own stack of
// screens. Switching tabs keeps every stack; back pops the current tab's stack
// and never jumps to the start. Pure functions, so they are tested without a UI.

export const TABS = ['today', 'kitchen', 'money', 'home'] as const;
export type TabKey = (typeof TABS)[number];

/**
 * The household focus (docs/DECISIONS.md): the app is the shared fridge door for the people of
 * one home. Money moves under "Us" (the Home tab) and the game (world, quests, chests, creatures,
 * dungeons, Hub play) is switched off. The code stays; turn the flag off to bring it back.
 */
export const HOUSEHOLD_FOCUS = true;

/** The tabs drawn in the tab bar. Money stays a tab in the state but is reached from Us. */
export const shownTabs = (focus: boolean = HOUSEHOLD_FOCUS): readonly TabKey[] => (focus ? TABS.filter((t) => t !== 'money') : TABS);

/** Screens of the game, hidden while the household focus is on. */
export const GAME_ROUTES: readonly RouteName[] = ['world', 'house', 'quests', 'items', 'creatures', 'chests', 'chest-open', 'dungeons', 'dungeon', 'battle', 'online'];

/** Screens that can be pushed onto a tab. A tab's root has the tab's name. */
export type RouteName =
  | TabKey
  | 'world'
  | 'house'
  | 'quests'
  | 'items'
  | 'creatures'
  | 'chests'
  | 'chest-open'
  | 'dungeons'
  | 'dungeon'
  | 'battle'
  | 'online'
  | 'tasks'
  | 'routines'
  | 'calendar'
  | 'library'
  | 'notes'
  | 'contacts'
  | 'inventory'
  | 'wishlists'
  | 'documents'
  | 'avatar'
  | 'settings'
  | 'settings-page'
  | 'plan'
  | 'shopping'
  | 'pantry'
  | 'recipes'
  | 'recipe'
  | 'recipe-edit'
  | 'expenses'
  | 'budgets'
  | 'owes'
  | 'categories'
  | 'bills'
  | 'receipts'
  | 'savings';

export interface Route {
  /** Unique within the state; React's key for the screen. */
  key: string;
  name: RouteName;
  params?: Record<string, string>;
}

export interface NavState {
  tab: TabKey;
  stacks: Record<TabKey, Route[]>;
  /** Tabs opened at least once; the others are not drawn yet. */
  opened: TabKey[];
  seq: number;
}

export function initialNav(tab: TabKey = 'today'): NavState {
  const stacks = Object.fromEntries(TABS.map((t) => [t, [{ key: t, name: t }]])) as Record<TabKey, Route[]>;
  return { tab, stacks, opened: [tab], seq: 0 };
}

/** The screen on top of the current tab. */
export const top = (s: NavState): Route => s.stacks[s.tab][s.stacks[s.tab].length - 1];

/** How many screens the current tab holds; more than one means back is possible. */
export const depth = (s: NavState): number => s.stacks[s.tab].length;

/** Opens a screen on top of the current tab. */
export function push(s: NavState, name: RouteName, params?: Record<string, string>): NavState {
  const seq = s.seq + 1;
  const route: Route = { key: `${name}-${seq}`, name, params };
  return { ...s, seq, stacks: { ...s.stacks, [s.tab]: [...s.stacks[s.tab], route] } };
}

/** Replaces the top screen's params (a settings page that opens another). */
export function replaceTop(s: NavState, name: RouteName, params?: Record<string, string>): NavState {
  const seq = s.seq + 1;
  const stack = s.stacks[s.tab];
  const route: Route = { key: `${name}-${seq}`, name, params };
  return { ...s, seq, stacks: { ...s.stacks, [s.tab]: [...stack.slice(0, -1), route] } };
}

/** Goes back one screen in the current tab; null at a tab's root (the system decides then). */
export function back(s: NavState): NavState | null {
  const stack = s.stacks[s.tab];
  if (stack.length <= 1) return null;
  return { ...s, stacks: { ...s.stacks, [s.tab]: stack.slice(0, -1) } };
}

/**
 * Shows a tab with its stack as it was left. Tapping the tab that is already
 * shown goes back to its root, as on iOS and Android.
 */
export function switchTab(s: NavState, tab: TabKey): NavState {
  if (tab === s.tab) {
    const stack = s.stacks[tab];
    return stack.length > 1 ? { ...s, stacks: { ...s.stacks, [tab]: stack.slice(0, 1) } } : s;
  }
  return { ...s, tab, opened: s.opened.includes(tab) ? s.opened : [...s.opened, tab] };
}

/** Shows a tab at its root, then opens a screen on it (a shortcut from elsewhere). */
/** The tab that holds a Money screen: Us while the household focus is on, else Money. */
export const moneyTab = (focus: boolean = HOUSEHOLD_FOCUS): TabKey => (focus ? 'home' : 'money');

export function openIn(s: NavState, tab: TabKey, name?: RouteName, params?: Record<string, string>): NavState {
  const shown = { ...s, tab, opened: s.opened.includes(tab) ? s.opened : [...s.opened, tab], stacks: { ...s.stacks, [tab]: s.stacks[tab].slice(0, 1) } };
  return name ? push(shown, name, params) : shown;
}
