// The shell of the app (#151, #181): a bottom tab bar with Today, Kitchen, the
// centre Add button, Money and Home; each tab keeps its own stack of screens; the
// avatar at the top left opens the menu with the space switch, the World, Avatar
// and Settings. See docs/DESIGN.md.

import { useCallback, useEffect, useMemo, useRef, useState, type ReactNode } from 'react';
import { useTranslation } from 'react-i18next';
import { BackHandler, Platform, ScrollView, View, useWindowDimensions } from 'react-native';

import { useHub } from './data/hub';
import { useEveningReminder } from './shell/useEveningReminder';
import { clearLink, offerLink, useSharedLink } from './features/sharedLink';
import type { Kind } from './features/quickadd';
import { dungeonTextKey, type Battle } from './features/battle';
import { HOUSEHOLD_FOCUS, back as goBack, depth, initialNav, moneyTab, openIn, push, replaceTop, shownTabs, switchTab, top, type NavState, type Route, type RouteName, type TabKey } from './nav';
import { Onboarding } from './Onboarding';
import { personal, type Space } from './offline/collection';
import { AvatarEditor } from './screens/AvatarEditor';
import { CalendarScreen } from './screens/Calendar';
import { ContactsScreen } from './screens/Contacts';
import { DocumentsScreen } from './screens/Documents';
import { JoinOffer } from './screens/Households';
import { InventoryScreen } from './screens/Inventory';
import { KitchenScreen } from './screens/Kitchen';
import { MoneyScreen } from './screens/Money';
import { NotesScreen } from './screens/Notes';
import { PantryScreen } from './screens/Pantry';
import { PlannerScreen } from './screens/Planner';
import { AddSheet } from './screens/AddSheet';
import { QuickAdd } from './screens/QuickAdd';
import { RecipesScreen } from './screens/Recipes';
import { HomeTab } from './screens/HomeTab';
import { WorldScreen } from './screens/WorldScreen';
import { HouseScreen } from './screens/HouseScreen';
import { RewardsScreen } from './screens/Rewards';
import { ChestOpenScreen } from './screens/ChestOpenScreen';
import { BattleScreen } from './screens/BattleScreen';
import { DungeonScreen, DungeonsScreen } from './screens/Dungeons';
import { OnlineScreen, onlinePageTitle, type OnlinePage } from './screens/Online';
import { LibraryScreen } from './screens/Library';
import { BillsView } from './screens/Bills';
import { ReceiptsView } from './screens/Receipts';
import { SavingsView } from './screens/Savings';
import { BudgetsScreen } from './screens/money/Budgets';
import { CategoriesScreen } from './screens/money/Categories';
import { ExpensesScreen } from './screens/money/Expenses';
import { OwesScreen } from './screens/money/Owes';
import { RecipeDetail } from './screens/recipes/RecipeDetail';
import { RecipeEditor } from './screens/recipes/RecipeEditor';
import { RoutinesScreen } from './screens/Routines';
import { SettingsScreen, type Appearance, type SettingsPage } from './screens/Settings';
import { ShoppingScreen } from './screens/Shopping';
import { TasksScreen } from './screens/Tasks';
import { TodayScreen } from './screens/Today';
import { WishlistScreen } from './screens/Wishlist';
import { AvatarMenu } from './shell/AvatarMenu';
import { RouteHost } from './shell/RouteHost';
import { useSpaces } from './shell/spaces';
import { Avatar } from './ui/Avatar';
import { TabBar, ToastProvider, type Tab } from './ui/design';
import type { Enter } from './ui/motion';
import { colors, size, styles } from './ui/kit';

interface ShellProps {
  appearance: Appearance;
  onAppearance: (value: Appearance) => void;
  onSignOut: () => void;
  onLanguage: (code: string | null) => void;
}

export function Home({ joinToken, onJoinDone, ...props }: ShellProps & { joinToken: string | null; onJoinDone: () => void }) {
  const hub = useHub();
  const { width } = useWindowDimensions();
  const wide = width >= size['tablet-from'];

  // The language chosen in the profile follows the person to every device.
  const language = hub.profile.language;
  const { onLanguage } = props;
  useEffect(() => {
    if (hub.profileLoaded) onLanguage(language || null);
  }, [language, hub.profileLoaded, onLanguage]);

  if (hub.onboarding) {
    return (
      // The first start fills the screen: progress on top, the step in the middle, the actions at the bottom (#195).
      <View style={{ flex: 1, backgroundColor: colors.paper }}>
        <Onboarding onLanguage={onLanguage} joinToken={joinToken} />
      </View>
    );
  }

  if (joinToken) {
    return (
      <ScrollView contentContainerStyle={{ padding: size.gutter, flexGrow: 1, justifyContent: 'center' }}>
        <View style={[styles.sheet, { width: '100%', maxWidth: 352, alignSelf: 'center' }]}>
          <JoinOffer token={joinToken} onDone={onJoinDone} />
        </View>
      </ScrollView>
    );
  }

  return <Shell {...props} />;
}

const TAB_ICONS: Record<TabKey, Tab['icon']> = { today: 'today', kitchen: 'kitchen', money: 'money', home: 'home' };

/** The titles of the screens, by route. */
const TITLES: Record<RouteName, string> = {
  today: 'area-today',
  kitchen: 'area-kitchen',
  money: 'area-money',
  world: 'area-world',
  house: 'house-title-mine',
  quests: 'rewards-tab-quests',
  items: 'rewards-tab-items',
  creatures: 'rewards-tab-creatures',
  chests: 'rewards-tab-chests',
  'chest-open': 'rewards-tab-chests',
  dungeons: 'screen-dungeons',
  dungeon: 'screen-dungeons',
  battle: 'screen-dungeons',
  online: 'screen-online',
  home: HOUSEHOLD_FOCUS ? 'area-us' : 'area-home',
  tasks: 'screen-all-tasks',
  routines: 'home-section-routines',
  calendar: 'home-section-calendar',
  library: 'screen-library',
  notes: 'home-section-notes',
  contacts: 'home-section-contacts',
  inventory: 'home-section-inventory',
  wishlists: 'home-section-wishlists',
  documents: 'home-section-documents',
  avatar: 'home-section-avatar',
  settings: 'screen-settings',
  'settings-page': 'screen-settings',
  plan: 'kitchen-plan',
  shopping: 'kitchen-shopping',
  pantry: 'kitchen-pantry',
  recipes: 'kitchen-recipes',
  recipe: 'kitchen-recipes',
  'recipe-edit': 'recipes-edit-heading',
  expenses: 'money-screen-expenses',
  budgets: 'money-budgets',
  owes: 'money-owes',
  categories: 'money-categories',
  bills: 'money-card-bills',
  receipts: 'money-view-receipts',
  savings: 'money-card-savings',
};

const PAGE_TITLES: Record<SettingsPage, string> = {
  profile: 'screen-profile',
  households: 'screen-household',
  appearance: 'screen-appearance',
  about: 'screen-about',
  gallery: 'screen-gallery',
  world: 'settings-world',
};


function Shell({ appearance, onAppearance, onSignOut, onLanguage }: ShellProps) {
  const { t } = useTranslation();
  const hub = useHub();
  const [nav, setNav] = useState<NavState>(() => initialNav());
  const [chosen, setChosen] = useState<Space>(personal);
  const [menu, setMenu] = useState(false);
  const [quick, setQuick] = useState(false);
  const [shared, setShared] = useState<string | null>(null);
  const [more, setMore] = useState<{ kind: Kind | null; text: string; space: Space } | null>(null);
  const handed = useRef<string | null>(null);
  // A battle that was just started, so its screen shows it without asking the server again.
  const battleCache = useRef(new Map<number, Battle>());
  const { spaces, current, currentLabel, me, peopleOf } = useSpaces(hub, chosen);
  useEveningReminder();

  const go = useCallback((name: RouteName, params?: Record<string, string>) => setNav((s) => push(s, name, params)), []);
  const back = useCallback(() => {
    if (Platform.OS === 'web' && typeof window !== 'undefined' && window.history.length > 1 && window.history.state?.household) window.history.back();
    else setNav((s) => goBack(s) ?? s);
  }, []);

  // A link shared from another app opens the Add sheet with the link filled in.
  const sharedLink = useSharedLink();
  useEffect(() => {
    if (!sharedLink || sharedLink === handed.current) return;
    setShared(sharedLink);
    clearLink();
    setQuick(true);
  }, [sharedLink]);

  /** Hands a recipe link to the recipe import in Kitchen. */
  const importRecipe = (url: string, s: Space) => {
    setChosen(s);
    setNav((n) => openIn(n, 'kitchen', 'recipes'));
    handed.current = url;
    offerLink(url);
  };

  // Android's back button goes back in the tab; at a tab's root the system decides.
  useEffect(() => {
    if (Platform.OS !== 'android') return;
    const sub = BackHandler.addEventListener('hardwareBackPress', () => {
      let handled = false;
      setNav((s) => {
        const next = goBack(s);
        handled = next !== null;
        return next ?? s;
      });
      return handled || depth(nav) > 1;
    });
    return () => sub.remove();
  }, [nav]);

  // The browser's back button does the same on the web: every opened screen is a history entry.
  useEffect(() => {
    if (Platform.OS !== 'web' || typeof window === 'undefined') return;
    const onPop = () => setNav((s) => goBack(s) ?? s);
    window.addEventListener('popstate', onPop);
    return () => window.removeEventListener('popstate', onPop);
  }, []);
  const seq = nav.seq;
  useEffect(() => {
    if (Platform.OS === 'web' && typeof window !== 'undefined' && seq > 0) window.history.pushState({ household: seq }, '');
  }, [seq]);

  // Alt+N opens "Add" on the web from any screen (Ctrl/Cmd+N belongs to the browser).
  useEffect(() => {
    if (Platform.OS !== 'web') return;
    const onKey = (e: KeyboardEvent) => {
      if (e.altKey && !e.ctrlKey && !e.metaKey && e.code === 'KeyN') {
        e.preventDefault();
        setQuick(true);
      }
    };
    document.addEventListener('keydown', onKey);
    return () => document.removeEventListener('keydown', onKey);
  }, []);

  const tabs: Tab[] = useMemo(() => shownTabs().map((k) => ({ key: k, icon: TAB_ICONS[k], label: t(k === 'home' && HOUSEHOLD_FOCUS ? 'area-us' : `area-${k}`) })), [t]);

  const screen = (route: Route): { title: string; body: ReactNode; scroll?: boolean; bare?: boolean } => {
    const titled = (body: ReactNode, title?: string) => ({ title: title ?? t(TITLES[route.name]), body });
    switch (route.name) {
      case 'today':
        return titled(<TodayScreen onAdd={() => setQuick(true)} onBills={() => setNav((s) => openIn(s, moneyTab(), 'bills'))} onTasks={() => go('tasks')} onCalendar={() => go('calendar')} />);
      case 'kitchen':
        return titled(<KitchenScreen space={current} onOpen={(place, params) => go(place, params)} />);
      case 'plan':
        return titled(<PlannerScreen space={current} initialRecipe={route.params?.recipe} />);
      case 'shopping':
        return titled(<ShoppingScreen key={route.key} space={current} initialList={route.params?.list} fromLists={route.params?.from === 'lists'} onOpenList={(list) => go('shopping', { list, from: 'lists' })} onLeave={back} />);
      case 'pantry':
        return titled(<PantryScreen space={current} />);
      case 'recipes':
        return titled(<RecipesScreen space={current} onOpen={(id) => go('recipe', { id })} onEdit={(id) => go('recipe-edit', id ? { id } : undefined)} />);
      case 'recipe': {
        const id = route.params?.id ?? '';
        return titled(
          <RecipeDetail
            key={id}
            space={current}
            row={id}
            onEdit={() => go('recipe-edit', { id })}
            onPlan={() => go('plan', { recipe: id })}
            onGone={back}
          />,
          hub.recipes.find(id)?.title,
        );
      }
      case 'recipe-edit': {
        const id = route.params?.id ?? null;
        return titled(
          <RecipeEditor
            key={id ?? 'new'}
            space={current}
            row={id}
            onDone={(saved) => setNav((s) => {
              const after = goBack(s) ?? s;
              return saved && !id ? push(after, 'recipe', { id: saved }) : after;
            })}
          />,
          t(id ? 'recipes-edit-heading' : 'recipes-add-heading'),
        );
      }
      case 'money':
        return titled(<MoneyScreen space={current} onOpen={go} />);
      case 'expenses':
        return titled(<ExpensesScreen space={current} />);
      case 'budgets':
        return titled(<BudgetsScreen space={current} />);
      case 'owes':
        return titled(<OwesScreen space={current} />);
      case 'categories':
        return titled(<CategoriesScreen space={current} />);
      case 'bills':
        return titled(<BillsView space={current} start={route.params?.start} />);
      case 'receipts':
        return titled(<ReceiptsView space={current} start={route.params?.start} />);
      case 'savings':
        return titled(<SavingsView space={current} />);
      case 'home':
        return titled(<HomeTab space={current} people={peopleOf(current)} onOpen={go} />);
      case 'world':
        // Full screen, without header or tab bar (#253).
        return { ...titled(<WorldScreen
              onChest={() => go('chest-open', { ids: 'all' })}
              onDungeon={(key) => go('dungeon', { key })}
              onHouse={(owner) => go('house', owner ? { user: String(owner.id), name: owner.name } : undefined)}
              neighbours={peopleOf(current)
                .filter((p) => p.id !== hub.user.id)
                .map((p) => ({ id: p.id, name: p.first_name || p.name || '' }))}
              onClose={back}
            />), bare: true };
      case 'house': {
        const user = route.params?.user;
        return { ...titled(<HouseScreen key={route.key} owner={user ? { id: Number(user), name: route.params?.name ?? '' } : undefined} onClose={back} />), bare: true };
      }
      case 'quests':
      case 'items':
      case 'creatures':
      case 'chests':
        return titled(
          <RewardsScreen
            key={route.key}
            tab={route.name}
            boostToUse={route.params?.use}
            onOpenChests={(ids) => go('chest-open', { ids: ids === 'all' ? 'all' : ids.join(',') })}
          />,
        );
      case 'chest-open': {
        const ids = route.params?.ids ?? 'all';
        return {
          ...titled(
            <ChestOpenScreen
              key={route.key}
              ids={ids === 'all' ? 'all' : ids.split(',').map(Number)}
              onDone={back}
              onUseBoost={(item) => setNav((s) => replaceTop(s, 'items', { use: item }))}
            />,
          ),
          bare: true,
        };
      }
      case 'dungeons':
        return titled(<DungeonsScreen onOpen={(key) => go('dungeon', { key })} onBattle={(id) => go('battle', { id: String(id) })} />);
      case 'dungeon': {
        const key = route.params?.key ?? '';
        return titled(
          <DungeonScreen key={route.key} dungeonKey={key} onBattle={(b) => { battleCache.current.set(b.id, b); go('battle', { id: String(b.id) }); }} />,
          t(dungeonTextKey(key)),
        );
      }
      case 'battle': {
        const id = Number(route.params?.id ?? 0);
        return {
          ...titled(
            <BattleScreen
              key={route.key}
              battleId={id}
              initial={battleCache.current.get(id)}
              onLeave={back}
              onChest={(chest) => setNav((s) => replaceTop(s, 'chest-open', { ids: String(chest) }))}
            />,
          ),
          bare: true,
        };
      }
      case 'online': {
        const page = (route.params?.page ?? 'main') as OnlinePage;
        return titled(
          <OnlineScreen
            key={route.key}
            page={page}
            id={Number(route.params?.id ?? 0)}
            onPage={(next, id) => go('online', id === undefined ? { page: next } : { page: next, id: String(id) })}
            onRecipe={(row) => go('recipe', { id: row })}
          />,
          t(onlinePageTitle(page)),
        );
      }
      case 'tasks':
        return titled(<TasksScreen space={current} />);
      case 'routines':
        return titled(<RoutinesScreen space={current} />);
      case 'calendar':
        return titled(<CalendarScreen />);
      case 'library':
        return titled(<LibraryScreen space={current} onOpen={go} />);
      case 'notes':
        return titled(<NotesScreen key={route.key} space={current} open={route.params?.open} />);
      case 'contacts':
        return titled(<ContactsScreen space={current} />);
      case 'inventory':
        return titled(<InventoryScreen space={current} />);
      case 'wishlists':
        return titled(<WishlistScreen space={current} />);
      case 'documents':
        return titled(<DocumentsScreen space={current} />);
      case 'avatar':
        return titled(<AvatarEditor />);
      case 'settings':
      case 'settings-page': {
        const page = (route.params?.page ?? null) as SettingsPage | null;
        return titled(
          <SettingsScreen page={page} onPage={(next) => go('settings-page', { page: next })} appearance={appearance} onAppearance={onAppearance} onSignOut={onSignOut} onLanguage={onLanguage} />,
          page ? t(PAGE_TITLES[page]) : t('screen-settings'),
        );
      }
    }
  };

  const avatar = <Avatar person={me} size={36} label={t('menu-open')} />;

  // How the screen now shown came into view: a tab switch, a push or a pop (#189).
  const last = useRef({ tab: nav.tab, depth: nav.stacks[nav.tab].length });
  const shownDepth = nav.stacks[nav.tab].length;
  const enter: Enter = nav.tab !== last.current.tab ? 'tab' : shownDepth > last.current.depth ? 'push' : shownDepth < last.current.depth ? 'pop' : 'none';
  useEffect(() => {
    last.current = { tab: nav.tab, depth: shownDepth };
  });

  return (
    <ToastProvider bottom={size['tab-bar'] + 88}>
      <View style={{ flex: 1, backgroundColor: colors.paper }}>
        <View style={{ flex: 1 }}>
          {nav.opened.map((tab) =>
            nav.stacks[tab].map((route, i) => {
              const { title, body, scroll, bare } = screen(route);
              const visible = tab === nav.tab && i === nav.stacks[tab].length - 1;
              // A screen of its own, without header or tab bar: opening chests (#232) and the world (#253).
              if (bare) return visible ? <View key={route.key} style={{ position: 'absolute', top: 0, left: 0, right: 0, bottom: 0, zIndex: 10 }}>{body}</View> : null;
              return (
                <RouteHost
                  key={route.key}
                  visible={visible}
                  title={title}
                  canBack={i > 0}
                  onBack={back}
                  avatar={avatar}
                  onMenu={() => setMenu(true)}
                  spaceName={currentLabel}
                  space={current}
                  scroll={scroll}
                  enter={visible ? enter : 'none'}
                >
                  {body}
                </RouteHost>
              );
            }),
          )}
        </View>
        {['chest-open', 'world', 'house', 'battle'].includes(top(nav).name) ? null : <TabBar tabs={tabs} current={nav.tab} onTab={(k) => setNav((s) => switchTab(s, k as TabKey))} onAdd={() => setQuick(true)} addLabel={t('nav-add')} label={t('nav-areas')} />}
        <AvatarMenu
          visible={menu}
          onClose={() => setMenu(false)}
          spaces={spaces}
          current={current}
          peopleOf={peopleOf}
          onSpace={(s) => {
            setChosen(s);
            setMenu(false);
          }}
          onOpen={(route) => {
            setMenu(false);
            if (top(nav).name !== route) go(route);
          }}
          onNewHousehold={() => {
            setMenu(false);
            go('settings-page', { page: 'households' });
          }}
        />
        <AddSheet
          visible={quick}
          onClose={() => {
            setQuick(false);
            setShared(null);
          }}
          tab={nav.tab}
          spaces={spaces}
          space={current}
          initialText={shared}
          onRecipeLink={importRecipe}
          onScan={(s) => {
            setChosen(s);
            setNav((n) => openIn(n, moneyTab(), 'receipts', { start: 'scan' }));
          }}
          onMore={(kind, text, s) => {
            setQuick(false);
            setMore({ kind, text, space: s });
          }}
        />
        <QuickAdd
          space={more?.space ?? current}
          label={spaces.find((x) => more && x.space === more.space)?.label ?? currentLabel}
          visible={more !== null}
          initialKind={more?.kind}
          initialText={more?.text}
          onClose={() => setMore(null)}
        />
      </View>
    </ToastProvider>
  );
}
