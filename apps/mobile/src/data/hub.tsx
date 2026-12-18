// Everything the signed-in person has on this device: the five lists that work
// offline, the households, and the profile. One place loads, saves and syncs
// them, so that screens only read and queue changes.

import AsyncStorage from '@react-native-async-storage/async-storage';
import { createContext, useContext, useEffect, useMemo, useReducer, type ReactNode } from 'react';
import i18next from 'i18next';
import { AppState } from 'react-native';

import { api, request, send, type Household, type Profile, type User } from '../api/client';
import { Calendar } from '../features/calendar';
import { Contacts } from '../features/contacts';
import { Inventory } from '../features/inventory';
import { Notes } from '../features/notes';
import { AvatarStore } from '../features/avatar';
import { BattleStore } from '../features/battle';
import { HouseStore } from '../features/house';
import { TownStore } from '../features/town';
import { OnlineStore } from '../features/online';
import { PocketStore } from '../features/pocket';
import { BoostStore } from '../features/boosts';
import { Rewards } from '../features/quests';
import { Tasks } from '../features/tasks';
import { Recipes } from '../features/recipes';
import { MealPlans, Meals } from '../features/meals';
import { Receipts } from '../features/receipts';
import { Bills, SavingEntries, SavingGoals, fromServerBill } from '../features/bills';
import { Budgets, ExpenseCategories, Expenses } from '../features/money';
import { ShoppingItems, ShoppingLists } from '../features/shopping';
import { People, Wishes } from '../features/wishlist';
import { CollectionSync } from '../offline/sync';

const RETRY_MS = 30_000;

export class Hub {
  readonly tasks = new Tasks();
  readonly contacts = new Contacts();
  readonly inventory = new Inventory();
  readonly notes = new Notes();
  readonly calendar = new Calendar();
  readonly recipes = new Recipes();
  readonly people = new People();
  readonly wishes = new Wishes(this.people);
  readonly mealPlans = new MealPlans();
  readonly meals = new Meals(this.mealPlans, this.recipes);
  readonly shoppingLists = new ShoppingLists();
  readonly shoppingItems = new ShoppingItems(this.shoppingLists);
  readonly expenseCategories = new ExpenseCategories();
  readonly expenses = new Expenses(this.expenseCategories);
  readonly budgets = new Budgets(this.expenseCategories);
  readonly bills = new Bills(this.expenseCategories);
  readonly receipts = new Receipts(this.expenseCategories);
  readonly savingGoals = new SavingGoals();
  readonly savingEntries = new SavingEntries(this.savingGoals);

  /** Daily quests, chests and creatures. The server owns them, so they need a connection. */
  readonly rewards = new Rewards(request);
  /** The person's avatar and equipment. The server owns them, so they need a connection. */
  readonly avatar = new AvatarStore(request);
  /** The person's boost items. The server owns them, so they need a connection. */
  readonly boosts = new BoostStore(request);
  /** Dungeons and battles. The server owns them, so they need a connection. */
  readonly battles = new BattleStore(request);
  /** What the person found in the world. The server owns it, so it needs a connection. */
  readonly pocket = new PocketStore(request);
  /** The person's house. The server owns it, so it needs a connection. */
  readonly house = new HouseStore(request);
  /** The person's town decorations. The server owns them, so they need a connection. */
  readonly town = new TownStore(request);
  /** Online play through a Hub (#287). Only through the server, so it needs a connection. */
  readonly online = new OnlineStore(request);

  readonly syncs = [
    new CollectionSync('tasks', this.tasks, {
      list: async (since) => {
        const r = await api_get<{ tasks: never[]; head: number }>(`/api/tasks?since=${since}`);
        return { items: r.tasks, head: r.head };
      },
      send,
    }, AsyncStorage),
    new CollectionSync('contacts', this.contacts, {
      list: async (since) => {
        const r = await api_get<{ contacts: never[]; head: number }>(`/api/contacts?since=${since}`);
        return { items: r.contacts, head: r.head };
      },
      send,
    }, AsyncStorage),
    new CollectionSync('inventory', this.inventory, {
      list: (since) => api_get(`/api/items?since=${since}`),
      send,
    }, AsyncStorage),
    new CollectionSync('notes', this.notes, {
      list: async (since) => {
        const r = await api_get<{ notes: never[]; head: number }>(`/api/notes?since=${since}`);
        return { items: r.notes, head: r.head };
      },
      send,
    }, AsyncStorage),
    new CollectionSync('calendar', this.calendar, {
      list: async (since) => {
        const r = await api_get<{ entries: never[]; head: number }>(`/api/calendar?since=${since}`);
        return { items: r.entries, head: r.head };
      },
      send,
    }, AsyncStorage),
    new CollectionSync('recipes', this.recipes, {
      list: async (since) => {
        const r = await api_get<{ recipes: never[]; head: number }>(`/api/recipes?since=${since}`);
        return { items: r.recipes, head: r.head };
      },
      send,
    }, AsyncStorage),
    new CollectionSync('people', this.people, {
      list: async (since) => {
        const r = await api_get<{ people: never[]; head: number }>(`/api/people?since=${since}`);
        return { items: r.people, head: r.head };
      },
      send,
    }, AsyncStorage),
    new CollectionSync('wishes', this.wishes, {
      list: async (since) => {
        const r = await api_get<{ wishes: never[]; head: number }>(`/api/wishes?since=${since}`);
        return { items: r.wishes, head: r.head };
      },
      send,
    }, AsyncStorage),
    new CollectionSync('meal-plans', this.mealPlans, {
      list: async (since) => {
        const r = await api_get<{ plans: never[]; head: number }>(`/api/meal-plans?since=${since}`);
        return { items: r.plans, head: r.head };
      },
      send,
    }, AsyncStorage),
    new CollectionSync('meals', this.meals, {
      list: async (since) => {
        const r = await api_get<{ meals: never[]; head: number }>(`/api/meals?since=${since}`);
        return { items: r.meals, head: r.head };
      },
      send,
    }, AsyncStorage),
    new CollectionSync('shopping-lists', this.shoppingLists, {
      list: async (since) => {
        const r = await api_get<{ lists: never[]; head: number }>(`/api/shopping-lists?since=${since}`);
        return { items: r.lists, head: r.head };
      },
      send,
    }, AsyncStorage),
    new CollectionSync('expense-categories', this.expenseCategories, {
      list: async (since) => {
        const r = await api_get<{ categories: never[]; head: number }>(`/api/expense-categories?since=${since}`);
        return { items: r.categories, head: r.head };
      },
      send,
    }, AsyncStorage),
    new CollectionSync('bills', this.bills, {
      list: async (since) => {
        const r = await api_get<{ bills: Record<string, unknown>[]; head: number }>(`/api/bills?since=${since}`);
        return { items: r.bills.map(fromServerBill) as never[], head: r.head };
      },
      send,
    }, AsyncStorage),
    new CollectionSync('receipts', this.receipts, {
      list: async (since) => {
        const r = await api_get<{ receipts: never[]; head: number }>(`/api/receipts?since=${since}`);
        return { items: r.receipts, head: r.head };
      },
      send,
    }, AsyncStorage),
    new CollectionSync('saving-goals', this.savingGoals, {
      list: async (since) => {
        const r = await api_get<{ goals: never[]; head: number }>(`/api/saving-goals?since=${since}`);
        return { items: r.goals, head: r.head };
      },
      send,
    }, AsyncStorage),
    new CollectionSync('saving-entries', this.savingEntries, {
      list: async (since) => {
        const r = await api_get<{ entries: never[]; head: number }>(`/api/saving-entries?since=${since}`);
        return { items: r.entries, head: r.head };
      },
      send,
    }, AsyncStorage),
    new CollectionSync('budgets', this.budgets, {
      list: async (since) => {
        const r = await api_get<{ budgets: never[]; head: number }>(`/api/budgets?since=${since}`);
        return { items: r.budgets, head: r.head };
      },
      send,
    }, AsyncStorage),
    new CollectionSync('expenses', this.expenses, {
      list: async (since) => {
        const r = await api_get<{ expenses: never[]; head: number }>(`/api/expenses?since=${since}`);
        return { items: r.expenses, head: r.head };
      },
      send,
    }, AsyncStorage),
    new CollectionSync('shopping-items', this.shoppingItems, {
      list: async (since) => {
        const r = await api_get<{ items: never[]; head: number }>(`/api/shopping-items?since=${since}`);
        return { items: r.items, head: r.head };
      },
      send,
    }, AsyncStorage),
  ];

  households: Household[] = [];
  profile: Profile = {};
  /** The profile was fetched at least once, or this device has none to show. */
  profileLoaded = false;
  /** The questions after the first sign-in are being asked: the profile was incomplete when first read. */
  onboarding = false;
  private listeners = new Set<() => void>();

  constructor(readonly user: User) {}

  subscribe(listener: () => void): () => void {
    this.listeners.add(listener);
    return () => this.listeners.delete(listener);
  }

  changed(): void {
    this.listeners.forEach((l) => l());
  }

  /** The locale dates and numbers are written for. */
  get formatLocale(): string {
    return this.profile.format_locale || i18next.language;
  }

  /** Whether the last attempt to reach the server failed. */
  get offline(): boolean {
    return this.syncs.some((s) => s.unreachable);
  }

  /** How many changes wait to be sent, over all lists. */
  get waiting(): number {
    return this.syncs.reduce((n, s) => n + s.collection.queued, 0);
  }

  /** Loads the copies on this device, then asks the server what changed. */
  async start(): Promise<void> {
    await Promise.all(this.syncs.map((s) => s.load(this.user.id)));
    this.syncs.forEach((s) => s.subscribe(() => this.changed()));
    await this.refresh();
  }

  /** Fetches households and profile, then sends and fetches every list. */
  async refresh(): Promise<void> {
    try {
      const { households } = await api.households();
      this.households = households;
      const ids = households.map((h) => h.id);
      for (const s of this.syncs) s.collection.householdsAre(ids);
    } catch {
      // Offline: keep the households the lists were fetched for.
    }
    try {
      this.profile = await api.profile();
      if (!this.profileLoaded) this.onboarding = !(this.profile.handle && this.profile.first_name);
      this.profileLoaded = true;
    } catch {
      // Offline: the profile is not needed to use the lists.
    }
    this.changed();
    await this.syncAll();
  }

  async syncAll(): Promise<void> {
    // Wishes name people and items name lists, so those reach the server first.
    const run = (s: (typeof this.syncs)[number]) => s.persist().then(() => s.sync());
    const later = ['wishes', 'shopping-items', 'meals', 'expenses', 'budgets', 'bills', 'receipts', 'saving-entries'];
    await Promise.all(this.syncs.filter((s) => !later.includes(s.name)).map(run));
    await Promise.all(this.syncs.filter((s) => later.includes(s.name)).map(run));
    // What was just sent may have finished a quest.
    await this.rewards.refresh();
    this.changed();
  }

  /** Saves what was just queued and sends it. */
  save(): void {
    void this.syncAll();
  }
}

const api_get = <T,>(path: string): Promise<T> => request<T>('GET', path);

const HubContext = createContext<Hub | null>(null);

export function HubProvider({ user, children }: { user: User; children: ReactNode }) {
  const hub = useMemo(() => new Hub(user), [user]);
  useEffect(() => {
    void hub.start();
    // Try again now and then, and when the app comes back to the front.
    const timer = setInterval(() => void hub.syncAll(), RETRY_MS);
    const app = AppState.addEventListener('change', (state) => {
      if (state === 'active') void hub.refresh();
    });
    return () => {
      clearInterval(timer);
      app.remove();
    };
  }, [hub]);
  return <HubContext.Provider value={hub}>{children}</HubContext.Provider>;
}

/** The hub; the screen draws again whenever anything in it changes. */
export function useHub(): Hub {
  const hub = useContext(HubContext);
  if (!hub) throw new Error('useHub needs a HubProvider');
  const [, redraw] = useReducer((n: number) => n + 1, 0);
  useEffect(() => hub.subscribe(redraw), [hub]);
  return hub;
}
