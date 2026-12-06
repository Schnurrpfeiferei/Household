import { useEffect, useState } from 'react';
import { useTranslation } from 'react-i18next';
import { ScrollView, View, useWindowDimensions } from 'react-native';

import { useHub } from './data/hub';
import { Onboarding } from './Onboarding';
import { personal, sameSpace, type Space } from './offline/collection';
import { CalendarScreen } from './screens/Calendar';
import { ContactsScreen } from './screens/Contacts';
import { JoinOffer } from './screens/Households';
import { InventoryScreen } from './screens/Inventory';
import { NotesScreen } from './screens/Notes';
import { RoutinesScreen } from './screens/Routines';
import { SettingsScreen, type Appearance, type SettingsPage } from './screens/Settings';
import { TasksScreen } from './screens/Tasks';
import { TodayScreen } from './screens/Today';
import { Icon, IconButton, Pressable, Text, colors, radius, size, space, styles } from './ui/kit';

type Area = 'today' | 'kitchen' | 'money' | 'home';
type Section = 'tasks' | 'routines' | 'calendar' | 'notes' | 'contacts' | 'inventory';
type Place = { area: Area; section: Section | null } | { area: 'settings' | 'profile' | 'admin' };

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
];

/** Sections whose content belongs to one space, which the switcher chooses. */
const SPACED: Section[] = ['tasks', 'routines', 'notes', 'contacts', 'inventory'];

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
  const spaced = section !== null && SPACED.includes(section);
  const title =
    area === 'settings'
      ? t('screen-settings')
      : area === 'profile'
        ? t('screen-profile')
        : area === 'admin'
          ? t('screen-admin')
          : section
            ? t(SECTIONS.find((s) => s.section === section)!.label)
            : t(AREAS.find((a) => a.area === area)!.label);
  const goArea = (a: Area) => {
    setMenu(false);
    setPlace({ area: a, section: null });
  };
  const goOther = (a: 'settings' | 'profile' | 'admin') => {
    setMenu(false);
    setPlace({ area: a });
  };
  const inArea = (a: Area) => area === a;

  const header = (
    <View style={{ flexDirection: 'row', alignItems: 'center', gap: space.s3, zIndex: 5 }}>
      {section ? (
        <IconButton icon="back" label={t('action-back-to-home')} onPress={() => setPlace({ area: 'home', section: null })} />
      ) : null}
      <Text accessibilityRole="header" style={[styles.heading, { flex: 1 }]}>
        {title}
      </Text>
      {!wide ? (
        <>
          {isAdmin ? <IconButton icon="admin" label={t('screen-admin')} onPress={() => goOther('admin')} /> : null}
          <IconButton icon="profile" label={t('screen-profile')} onPress={() => goOther('profile')} />
          <IconButton icon="settings" label={t('screen-settings')} onPress={() => goOther('settings')} />
        </>
      ) : null}
    </View>
  );

  const spaceMenu = spaced ? (
        <View style={{ alignSelf: 'flex-start', zIndex: 10 }}>
          <Pressable
            accessibilityRole="button"
            accessibilityLabel={t('space-current', { name: currentLabel })}
            accessibilityState={{ expanded: menu }}
            onPress={() => setMenu(!menu)}
            style={{
              minHeight: size.control,
              borderRadius: radius.pill,
              backgroundColor: colors.surface,
              paddingHorizontal: space.s4,
              flexDirection: 'row',
              alignItems: 'center',
              gap: space.s2,
              boxShadow: colors.shadow,
            }}
          >
            <Icon name="household" size={18} />
            <Text style={styles.label}>{currentLabel}</Text>
          </Pressable>
          {menu ? (
            <View
              accessibilityLabel={t('space-switch')}
              style={{
                position: 'absolute',
                top: size.control + space.s2,
                right: 0,
                minWidth: 220,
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
                      minHeight: size.control,
                      justifyContent: 'center',
                      paddingHorizontal: space.s3,
                      borderRadius: radius.medium,
                      backgroundColor: selected ? colors.sunken : 'transparent',
                    }}
                  >
                    <Text style={selected ? styles.label : undefined}>{label}</Text>
                  </Pressable>
                );
              })}
              <View style={{ height: 1, backgroundColor: colors.line, marginVertical: space.s2 }} />
              <Pressable
                accessibilityRole="button"
                onPress={() => goOther('settings')}
                style={{ minHeight: size.control, justifyContent: 'center', paddingHorizontal: space.s3 }}
              >
                <Text style={styles.muted}>{t('space-new')}</Text>
              </Pressable>
            </View>
          ) : null}
        </View>
      ) : null;

  const body = (
    <>
      {spaceMenu}
      {area === 'today' ? <TodayScreen onOpenTask={() => setPlace({ area: 'home', section: 'tasks' })} /> : null}
      {area === 'kitchen' ? (
        <View style={[styles.sheet, styles.sheetFlat, { gap: space.s2 }]}>
          <Text style={styles.name}>{t('kitchen-empty-title')}</Text>
          <Text style={styles.note}>{t('kitchen-empty-note')}</Text>
        </View>
      ) : null}
      {area === 'money' ? (
        <View style={[styles.sheet, styles.sheetFlat, { gap: space.s2 }]}>
          <Text style={styles.name}>{t('money-empty-title')}</Text>
          <Text style={styles.note}>{t('money-empty-note')}</Text>
        </View>
      ) : null}
      {area === 'home' && !section ? (
        <View style={{ gap: space.s3 }} accessibilityLabel={t('area-home')}>
          {SECTIONS.map((s) => (
            <Pressable
              key={s.section}
              accessibilityRole="button"
              accessibilityLabel={t(s.label)}
              onPress={() => setPlace({ area: 'home', section: s.section })}
              style={({ pressed }) => [styles.sheet, { flexDirection: 'row', alignItems: 'center', justifyContent: 'space-between' }, pressed && { transform: [{ scale: 0.98 }] }]}
            >
              <Text style={styles.subheading}>{t(s.label)}</Text>
              <Text style={[styles.heading, { color: colors['ink-soft'] }]}>›</Text>
            </Pressable>
          ))}
        </View>
      ) : null}
      {section === 'tasks' ? <TasksScreen space={current} /> : null}
      {section === 'routines' ? <RoutinesScreen space={current} /> : null}
      {section === 'calendar' ? <CalendarScreen /> : null}
      {section === 'notes' ? <NotesScreen space={current} /> : null}
      {section === 'contacts' ? <ContactsScreen space={current} /> : null}
      {section === 'inventory' ? <InventoryScreen space={current} /> : null}
      {area === 'settings' || area === 'profile' || area === 'admin' ? (
        <SettingsScreen
          key={area}
          start={area === 'profile' ? 'profile' : area === 'admin' ? 'server' : null}
          isAdmin={isAdmin}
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
      contentContainerStyle={{ padding: size.gutter, gap: space.s4, width: '100%', maxWidth: size.column, alignSelf: 'center' }}
      keyboardShouldPersistTaps="handled"
    >
      {header}
      {body}
    </ScrollView>
  );

  const entry = (a: Area, vertical: boolean) => {
    const meta = AREAS.find((x) => x.area === a)!;
    const selected = inArea(a);
    return (
      <Pressable
        key={a}
        accessibilityRole={vertical ? 'button' : 'tab'}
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
            : { flex: 1, alignItems: 'center', gap: space.s1, minHeight: size.control }
        }
      >
        <View
          style={
            vertical
              ? undefined
              : {
                  paddingHorizontal: space.s4,
                  paddingVertical: space.s1,
                  borderRadius: radius.pill,
                  backgroundColor: selected ? colors.inverse : 'transparent',
                }
          }
        >
          <Icon name={meta.icon} color={!vertical && selected ? colors['on-inverse'] : selected ? colors.ink : colors['ink-soft']} />
        </View>
        <Text style={{ fontSize: vertical ? 15 : 11.5, fontWeight: '600', color: selected ? colors.ink : colors['ink-soft'] }}>
          {t(meta.label)}
        </Text>
      </Pressable>
    );
  };

  if (wide) {
    return (
      <View style={{ flex: 1, flexDirection: 'row' }}>
        <View style={{ width: size.sidebar, backgroundColor: colors.sunken, padding: space.s3, paddingTop: space.s4, gap: space.s5 }}>
          <Text style={[styles.subheading, { paddingHorizontal: space.s3 }]}>{t('app-name')}</Text>
          <View accessibilityLabel={t('nav-areas')} style={{ gap: space.s1 }}>
            {AREAS.map((a) => entry(a.area, true))}
          </View>
          <View style={{ marginTop: 'auto', gap: space.s1 }}>
            {isAdmin ? <SideButton icon="admin" label={t('screen-admin')} selected={area === 'admin'} onPress={() => goOther('admin')} /> : null}
            <SideButton icon="profile" label={t('screen-profile')} selected={area === 'profile'} onPress={() => goOther('profile')} />
            <SideButton icon="settings" label={t('screen-settings')} selected={area === 'settings'} onPress={() => goOther('settings')} />
          </View>
        </View>
        {content}
      </View>
    );
  }

  return (
    <View style={{ flex: 1 }}>
      {content}
      <View
        accessibilityRole="tablist"
        accessibilityLabel={t('nav-areas')}
        style={{ flexDirection: 'row', padding: space.s2, borderTopWidth: 1, borderTopColor: colors.line, backgroundColor: colors.surface }}
      >
        {AREAS.map((a) => entry(a.area, false))}
      </View>
    </View>
  );
}

function SideButton({ icon, label, selected, onPress }: { icon: 'admin' | 'profile' | 'settings'; label: string; selected: boolean; onPress: () => void }) {
  return (
    <Pressable
      accessibilityRole="button"
      accessibilityState={{ selected }}
      onPress={onPress}
      style={{
        minHeight: size.control,
        flexDirection: 'row',
        alignItems: 'center',
        gap: space.s3,
        paddingHorizontal: space.s3,
        borderRadius: radius.pill,
        backgroundColor: selected ? colors.surface : 'transparent',
        boxShadow: selected ? colors.shadow : 'none',
      }}
    >
      <Icon name={icon} color={selected ? colors.ink : colors['ink-soft']} />
      <Text style={{ fontWeight: '600', color: selected ? colors.ink : colors['ink-soft'] }}>{label}</Text>
    </Pressable>
  );
}
