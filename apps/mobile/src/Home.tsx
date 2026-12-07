import { useEffect, useState } from 'react';
import { useTranslation } from 'react-i18next';
import { Platform, ScrollView, View, useWindowDimensions } from 'react-native';

import { useHub } from './data/hub';
import { Onboarding } from './Onboarding';
import { avatarSplit } from './region';
import { personal, sameSpace, type Space } from './offline/collection';
import { CalendarScreen } from './screens/Calendar';
import { ContactsScreen } from './screens/Contacts';
import { JoinOffer } from './screens/Households';
import { InventoryScreen } from './screens/Inventory';
import { DocumentsScreen } from './screens/Documents';
import { AvatarEditor } from './screens/AvatarEditor';
import { RewardsScreen } from './screens/Rewards';
import { useSharedLink } from './features/sharedLink';
import { RecipesScreen } from './screens/Recipes';
import { WishlistScreen } from './screens/Wishlist';
import { NotesScreen } from './screens/Notes';
import { RoutinesScreen } from './screens/Routines';
import { MenuCard, SettingsScreen, type Appearance, type SettingsPage } from './screens/Settings';
import { TasksScreen } from './screens/Tasks';
import { QuickAdd } from './screens/QuickAdd';
import { TodayScreen } from './screens/Today';
import { AvatarStack, type Person } from './ui/Avatar';
import { DockProvider, useDockState } from './ui/dock';
import { PlannerScreen } from './screens/Planner';
import { MoneyScreen } from './screens/Money';
import { PantryScreen } from './screens/Pantry';
import { ShoppingScreen } from './screens/Shopping';
import { Choice, Icon, IconButton, Pressable, Text, TextInput, colors, radius, size, space, styles } from './ui/kit';

type Area = 'today' | 'kitchen' | 'money' | 'home';
type Section = 'tasks' | 'routines' | 'calendar' | 'notes' | 'contacts' | 'inventory' | 'wishlists' | 'documents' | 'rewards' | 'avatar';
type Place = { area: Area; section: Section | null } | { area: 'settings'; page: SettingsPage | null };

const AREAS: { area: Area; icon: 'today' | 'kitchen' | 'money' | 'home'; label: string }[] = [
  { area: 'today', icon: 'today', label: 'area-today' },
  { area: 'kitchen', icon: 'kitchen', label: 'area-kitchen' },
  { area: 'money', icon: 'money', label: 'area-money' },
  { area: 'home', icon: 'home', label: 'area-home' },
];

const SECTIONS: { section: Section; label: string }[] = [
  { section: 'tasks', label: 'home-section-tasks' },
  { section: 'routines', label: 'home-section-routines' },
  { section: 'calendar', label: 'home-section-calendar' },
  { section: 'notes', label: 'home-section-notes' },
  { section: 'contacts', label: 'home-section-contacts' },
  { section: 'inventory', label: 'home-section-inventory' },
  { section: 'wishlists', label: 'home-section-wishlists' },
  { section: 'documents', label: 'home-section-documents' },
  { section: 'rewards', label: 'home-section-rewards' },
  { section: 'avatar', label: 'home-section-avatar' },
];

/** Sections whose content belongs to one space, which the switcher chooses. */
const SPACED: Section[] = ['tasks', 'routines', 'notes', 'contacts', 'inventory', 'wishlists', 'documents'];

export function Home({
  isAdmin,
  joinToken,
  onJoinDone,
  appearance,
  onAppearance,
  onSignOut,
  onLanguage,
}: {
  isAdmin: boolean;
  joinToken: string | null;
  onJoinDone: () => void;
  appearance: Appearance;
  onAppearance: (value: Appearance) => void;
  onSignOut: () => void;
  onLanguage: (code: string | null) => void;
}) {
  const { t } = useTranslation();
  const hub = useHub();
  const { width } = useWindowDimensions();
  const wide = width >= size['tablet-from'];
  const [place, setPlace] = useState<Place>({ area: 'today', section: null });
  const [space_, setSpace] = useState<Space>(personal);
  const [menu, setMenu] = useState(false);
  const [kitchen, setKitchen] = useState<'recipes' | 'plan' | 'shopping' | 'pantry'>('recipes');
  // A link shared from another app opens the recipe import.
  const sharedLink = useSharedLink();
  useEffect(() => {
    if (!sharedLink) return;
    setPlace({ area: 'kitchen', section: null });
    setKitchen('recipes');
  }, [sharedLink]);
  const [searching, setSearching] = useState(false);
  const [quick, setQuick] = useState(false);
  const dock = useDockState();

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

  // The language chosen in the profile follows the person to every device.
  const language = hub.profile.language;
  useEffect(() => {
    if (hub.profileLoaded) onLanguage(language || null);
  }, [language, hub.profileLoaded, onLanguage]);

  // A household that was left no longer has a screen of its own.
  const spaces: { space: Space; label: string }[] = [
    { space: personal, label: t('space-personal') },
    ...hub.households.map((h) => ({ space: { kind: 'household', id: h.id } as Space, label: h.name })),
  ];
  const current = spaces.some((s) => sameSpace(s.space, space_)) ? space_ : personal;
  const currentLabel = spaces.find((s) => sameSpace(s.space, current))?.label ?? '';

  if (hub.onboarding) {
    return (
      <ScrollView contentContainerStyle={{ padding: size.gutter, flexGrow: 1, justifyContent: 'center' }}>
        <View style={wide ? [styles.sheet, { width: '100%', maxWidth: 480, alignSelf: 'center' }] : undefined}>
          <Onboarding onLanguage={onLanguage} />
        </View>
      </ScrollView>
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

  const area = place.area;
  const section = 'section' in place ? place.section : null;
  const page = 'page' in place ? place.page : null;
  const spaced = (section !== null && SPACED.includes(section)) || area === 'kitchen' || area === 'money';
  const PAGE_TITLES: Record<SettingsPage, string> = {
    profile: 'screen-profile',
    households: 'screen-household',
    appearance: 'screen-appearance',
    server: 'screen-admin',
    about: 'screen-about',
  };
  const title =
    area === 'settings'
      ? t(page ? PAGE_TITLES[page] : 'screen-settings')
      : section
        ? t(SECTIONS.find((s) => s.section === section)!.label)
        : t(AREAS.find((a) => a.area === area)!.label);
  const reset = () => {
    setMenu(false);
    setSearching(false);
  };
  const goArea = (a: Area) => {
    reset();
    setPlace({ area: a, section: null });
  };
  const goSettings = () => {
    reset();
    setPlace({ area: 'settings', page: null });
  };
  const back = () => {
    reset();
    if (area === 'settings') setPlace({ area: 'settings', page: null });
    else setPlace({ area: 'home', section: null });
  };
  const canBack = section !== null || (area === 'settings' && page !== null);

  // The people shown for a space: oneself for the personal space, the members otherwise.
  const me: Person = { id: hub.user.id, name: hub.profile.handle ?? hub.user.name, first_name: hub.profile.first_name, picture: hub.profile.picture };
  const peopleOf = (s: Space): Person[] =>
    s.kind === 'personal' ? [me] : (hub.households.find((h) => h.id === s.id)?.members ?? [me]);
  const stack = (s: Space, avatar: number) => {
    const people = peopleOf(s);
    const { shown, extra } = avatarSplit(people.length);
    return <AvatarStack people={people.slice(0, shown)} extra={extra} size={avatar} />;
  };

  const header = (
    <View style={{ flexDirection: 'row', alignItems: 'center', gap: space.s3, zIndex: 5 }}>
      {canBack ? <IconButton icon="back" label={t('action-back-to-home')} onPress={back} /> : null}
      <Text accessibilityRole="header" style={[styles.heading, { flex: 1 }]}>
        {title}
      </Text>
      {spaced ? (
        <View style={{ zIndex: 10 }}>
          <Pressable
            accessibilityRole="button"
            accessibilityLabel={t('space-current', { name: currentLabel })}
            accessibilityState={{ expanded: menu }}
            onPress={() => setMenu(!menu)}
            style={{ minHeight: size.control, justifyContent: 'center', paddingHorizontal: space.s1 }}
          >
            {stack(current, 32)}
          </Pressable>
          {menu ? (
            <View
              accessibilityLabel={t('space-switch')}
              style={{
                position: 'absolute',
                top: size.control + space.s2,
                right: 0,
                minWidth: 300,
                padding: space.s2,
                borderRadius: radius.large,
                backgroundColor: colors.surface,
                borderWidth: 1,
                borderColor: colors.line,
                boxShadow: colors.shadow,
                zIndex: 10,
              }}
            >
              {spaces.map(({ space: s, label }) => {
                const selected = sameSpace(s, current);
                return (
                  <Pressable
                    key={s.kind === 'personal' ? 'personal' : s.id}
                    accessibilityRole="button"
                    accessibilityLabel={t('space-current', { name: label })}
                    accessibilityState={{ selected }}
                    onPress={() => {
                      setSpace(s);
                      setMenu(false);
                    }}
                    style={{
                      minHeight: size.control + space.s2,
                      flexDirection: 'row',
                      alignItems: 'center',
                      gap: space.s3,
                      paddingHorizontal: space.s3,
                      paddingVertical: space.s2,
                      borderRadius: radius.medium,
                      backgroundColor: selected ? colors.sunken : 'transparent',
                    }}
                  >
                    {stack(s, 28)}
                    <Text style={[selected ? styles.label : undefined, { flex: 1 }]}>{label}</Text>
                    {selected ? <Icon name="tick" size={18} /> : null}
                  </Pressable>
                );
              })}
              <View style={{ height: 1, backgroundColor: colors.line, marginVertical: space.s2 }} />
              <Pressable
                accessibilityRole="button"
                onPress={() => {
                  reset();
                  setPlace({ area: 'settings', page: 'households' });
                }}
                style={{ minHeight: size.control, justifyContent: 'center', paddingHorizontal: space.s3 }}
              >
                <Text style={styles.muted}>{t('space-new')}</Text>
              </Pressable>
            </View>
          ) : null}
        </View>
      ) : null}
      {area !== 'settings' ? <IconButton icon="settings" label={t('screen-settings')} onPress={goSettings} /> : null}
    </View>
  );

  const body = (
    <>
      {area === 'today' ? <TodayScreen
          onAdd={() => setQuick(true)}
          onRewards={() => setPlace({ area: 'home', section: 'rewards' })}
          onAvatar={() => setPlace({ area: 'home', section: 'avatar' })}
        /> : null}
      {area === 'kitchen' ? (
        <View style={{ gap: space.s4 }}>
          <Choice
            label={t('kitchen-view')}
            value={kitchen}
            options={[
              { value: 'recipes' as const, label: t('kitchen-recipes') },
              { value: 'plan' as const, label: t('kitchen-plan') },
              { value: 'shopping' as const, label: t('kitchen-shopping') },
              { value: 'pantry' as const, label: t('kitchen-pantry') },
            ]}
            onChange={setKitchen}
          />
          {kitchen === 'recipes' ? <RecipesScreen space={current} /> : kitchen === 'plan' ? <PlannerScreen space={current} /> : kitchen === 'shopping' ? <ShoppingScreen space={current} /> : <PantryScreen space={current} />}
        </View>
      ) : null}
      {area === 'money' ? (
        <MoneyScreen space={current} />
      ) : null}
      {area === 'home' && !section ? (
        <View style={{ gap: space.s3 }} accessibilityLabel={t('area-home')}>
          {SECTIONS.map((s) => (
            <MenuCard key={s.section} title={t(s.label)} onPress={() => setPlace({ area: 'home', section: s.section })} />
          ))}
        </View>
      ) : null}
      {section === 'tasks' ? <TasksScreen space={current} /> : null}
      {section === 'routines' ? <RoutinesScreen space={current} /> : null}
      {section === 'calendar' ? <CalendarScreen /> : null}
      {section === 'notes' ? <NotesScreen space={current} /> : null}
      {section === 'contacts' ? <ContactsScreen space={current} /> : null}
      {section === 'inventory' ? <InventoryScreen space={current} /> : null}
      {section === 'wishlists' ? <WishlistScreen space={current} /> : null}
      {section === 'documents' ? <DocumentsScreen space={current} /> : null}
      {section === 'rewards' ? <RewardsScreen /> : null}
      {section === 'avatar' ? <AvatarEditor /> : null}
      {area === 'settings' ? (
        <SettingsScreen
          isAdmin={isAdmin}
          page={page}
          onPage={(next) => setPlace({ area: 'settings', page: next })}
          appearance={appearance}
          onAppearance={onAppearance}
          onSignOut={onSignOut}
          onLanguage={onLanguage}
        />
      ) : null}
    </>
  );

  const content = (
    <ScrollView
      style={{ flex: 1 }}
      contentContainerStyle={{
        padding: size.gutter,
        paddingBottom: size.control + space.s7 + space.s6,
        gap: space.s4,
        width: '100%',
        maxWidth: size.column,
        alignSelf: 'center',
      }}
      keyboardShouldPersistTaps="handled"
    >
      {header}
      {body}
    </ScrollView>
  );

  const entry = (a: Area, vertical: boolean) => {
    const meta = AREAS.find((x) => x.area === a)!;
    const selected = area === a;
    return (
      <Pressable
        key={a}
        accessibilityRole="button"
        accessibilityLabel={t(meta.label)}
        accessibilityState={{ selected }}
        onPress={() => goArea(a)}
        style={
          vertical
            ? {
                minHeight: size.control,
                flexDirection: 'row',
                alignItems: 'center',
                gap: space.s3,
                paddingHorizontal: space.s3,
                borderRadius: radius.pill,
                backgroundColor: selected ? colors.surface : 'transparent',
                boxShadow: selected ? colors.shadow : 'none',
              }
            : {
                width: size.control,
                height: size.control,
                alignItems: 'center',
                justifyContent: 'center',
                borderRadius: radius.pill,
                backgroundColor: selected ? colors.inverse : 'transparent',
              }
        }
      >
        <Icon name={meta.icon} color={!vertical && selected ? colors['on-inverse'] : selected ? colors.ink : colors['ink-soft']} />
        {vertical ? (
          <Text style={{ fontSize: 15, fontWeight: '600', color: selected ? colors.ink : colors['ink-soft'] }}>{t(meta.label)}</Text>
        ) : null}
      </Pressable>
    );
  };

  const { offer } = dock;
  const toggleLabel = offer.searchLabel ?? (offer.filters ? offer.filterLabel : undefined);
  const hasContext = offer.onAdd !== undefined || toggleLabel !== undefined;
  const island = {
    flexDirection: 'row' as const,
    alignItems: 'center' as const,
    gap: space.s1,
    padding: space.s1,
    borderRadius: radius.pill,
    backgroundColor: colors.surface,
    boxShadow: colors.shadow,
  };
  const round = (active: boolean, strong?: boolean) => ({
    width: size.control,
    height: size.control,
    alignItems: 'center' as const,
    justifyContent: 'center' as const,
    borderRadius: radius.pill,
    backgroundColor: strong || active ? colors.inverse : 'transparent',
  });

  const dockView = (
    <View
      pointerEvents="box-none"
      style={{
        position: 'absolute',
        left: wide ? size.sidebar : 0,
        right: 0,
        bottom: space.s4,
        alignItems: 'center',
        gap: space.s2,
        paddingHorizontal: size.gutter,
      }}
    >
      {searching && toggleLabel ? (
        <View style={[styles.sheet, { width: '100%', maxWidth: 420, gap: space.s3, padding: space.s3 }]}>
          {offer.searchLabel ? (
            <TextInput
              autoFocus
              accessibilityLabel={offer.searchLabel}
              placeholder={offer.searchLabel}
              value={dock.search}
              onChangeText={dock.setSearch}
              style={styles.input}
            />
          ) : null}
          {offer.filters ? (
            <View style={{ flexDirection: 'row', flexWrap: 'wrap', gap: space.s2 }}>
              {offer.filters.map((f) => {
                const on = (dock.filter ?? offer.filters![0].value) === f.value;
                return (
                  <Pressable
                    key={f.value}
                    accessibilityRole="button"
                    accessibilityState={{ selected: on }}
                    onPress={() => dock.setFilter(f.value)}
                    style={{
                      minHeight: size['control-small'],
                      justifyContent: 'center',
                      paddingHorizontal: space.s3,
                      borderRadius: radius.pill,
                      backgroundColor: on ? colors.inverse : colors.sunken,
                    }}
                  >
                    <Text style={{ fontWeight: '600', color: on ? colors['on-inverse'] : colors.ink }}>{f.label}</Text>
                  </Pressable>
                );
              })}
            </View>
          ) : null}
        </View>
      ) : null}
      <View pointerEvents="box-none" style={{ flexDirection: 'row', gap: space.s3 }}>
        {!wide ? (
          <View accessibilityRole="tablist" accessibilityLabel={t('nav-areas')} style={island}>
            {AREAS.map((a) => entry(a.area, false))}
          </View>
        ) : null}
        {hasContext ? (
          <View style={island}>
            {toggleLabel ? (
              <Pressable
                accessibilityRole="button"
                accessibilityLabel={toggleLabel}
                accessibilityState={{ expanded: searching }}
                onPress={() => setSearching(!searching)}
                style={round(searching)}
              >
                <Icon name="search" color={searching ? colors['on-inverse'] : colors.ink} />
              </Pressable>
            ) : null}
            {offer.onAdd ? (
              <Pressable accessibilityRole="button" accessibilityLabel={offer.addLabel} onPress={offer.onAdd} style={round(false, true)}>
                <Icon name="plus" color={colors['on-inverse']} />
              </Pressable>
            ) : null}
          </View>
        ) : null}
      </View>
    </View>
  );

  return (
    <DockProvider value={dock}>
      <View style={{ flex: 1, flexDirection: wide ? 'row' : 'column' }}>
        {wide ? (
          <View style={{ width: size.sidebar, backgroundColor: colors.sunken, padding: space.s3, paddingTop: space.s4, gap: space.s5 }}>
            <Text style={[styles.subheading, { paddingHorizontal: space.s3 }]}>{t('app-name')}</Text>
            <View accessibilityLabel={t('nav-areas')} style={{ gap: space.s1 }}>
              {AREAS.map((a) => entry(a.area, true))}
            </View>
          </View>
        ) : null}
        {content}
        {dockView}
        <QuickAdd space={current} label={currentLabel} visible={quick} onClose={() => setQuick(false)} />
      </View>
    </DockProvider>
  );
}
