import { useEffect, useState } from 'react';
import { useTranslation } from 'react-i18next';
import { Pressable, ScrollView, View } from 'react-native';

import { useHub } from './data/hub';
import { Onboarding } from './Onboarding';
import { personal, sameSpace, type Space } from './offline/collection';
import { CalendarScreen } from './screens/Calendar';
import { ContactsScreen } from './screens/Contacts';
import { JoinOffer } from './screens/Households';
import { InventoryScreen } from './screens/Inventory';
import { NotesScreen } from './screens/Notes';
import { RoutinesScreen } from './screens/Routines';
import { SettingsScreen, type Appearance } from './screens/Settings';
import { TasksScreen } from './screens/Tasks';
import { Heading, Text, colors, styles } from './ui/kit';

type Tab = 'tasks' | 'routines' | 'calendar' | 'notes' | 'contacts' | 'inventory' | 'settings';

const TABS: { tab: Tab; label: string }[] = [
  { tab: 'tasks', label: 'home-section-tasks' },
  { tab: 'routines', label: 'home-section-routines' },
  { tab: 'calendar', label: 'home-section-calendar' },
  { tab: 'notes', label: 'home-section-notes' },
  { tab: 'contacts', label: 'home-section-contacts' },
  { tab: 'inventory', label: 'home-section-inventory' },
  { tab: 'settings', label: 'screen-settings' },
];

/** Tabs whose content belongs to one space, which the switcher chooses. */
const SPACED: Tab[] = ['tasks', 'routines', 'notes', 'contacts', 'inventory'];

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
  const [tab, setTab] = useState<Tab>('tasks');
  const [space, setSpace] = useState<Space>(personal);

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
  const current = spaces.some((s) => sameSpace(s.space, space)) ? space : personal;

  if (hub.onboarding) {
    return (
      <ScrollView contentContainerStyle={{ padding: 16 }}>
        <Onboarding onLanguage={onLanguage} />
      </ScrollView>
    );
  }

  if (joinToken) {
    return (
      <ScrollView contentContainerStyle={{ padding: 16 }}>
        <JoinOffer token={joinToken} onDone={onJoinDone} />
      </ScrollView>
    );
  }

  return (
    <View style={{ flex: 1 }}>
      <View style={{ padding: 16, paddingBottom: 8, gap: 8 }}>
        <Heading>{t('app-name')}</Heading>
        {SPACED.includes(tab) ? (
          <View accessibilityLabel={t('space-switch')} style={styles.row}>
            {spaces.map(({ space: s, label }) => {
              const selected = sameSpace(s, current);
              return (
                <Pressable
                  key={s.kind === 'personal' ? 'personal' : s.id}
                  accessibilityRole="button"
                  accessibilityLabel={t('space-current', { name: label })}
                  accessibilityState={{ selected }}
                  onPress={() => setSpace(s)}
                  style={[styles.chip, selected && styles.chipSelected]}
                >
                  <Text style={selected ? styles.chipSelectedText : styles.chipText}>{label}</Text>
                </Pressable>
              );
            })}
          </View>
        ) : null}
      </View>

      <ScrollView style={{ flex: 1 }} contentContainerStyle={{ padding: 16, paddingTop: 8 }} keyboardShouldPersistTaps="handled">
        {tab === 'tasks' ? <TasksScreen space={current} /> : null}
        {tab === 'routines' ? <RoutinesScreen space={current} /> : null}
        {tab === 'calendar' ? <CalendarScreen /> : null}
        {tab === 'notes' ? <NotesScreen space={current} /> : null}
        {tab === 'contacts' ? <ContactsScreen space={current} /> : null}
        {tab === 'inventory' ? <InventoryScreen space={current} /> : null}
        {tab === 'settings' ? (
          <SettingsScreen
            isAdmin={isAdmin}
            appearance={appearance}
            onAppearance={onAppearance}
            onSignOut={onSignOut}
            onLanguage={onLanguage}
          />
        ) : null}
      </ScrollView>

      <ScrollView horizontal accessibilityRole="tablist" style={{ flexGrow: 0, borderTopWidth: 1, borderTopColor: colors.border }}>
        {TABS.map(({ tab: id, label }) => {
          const selected = id === tab;
          return (
            <Pressable
              key={id}
              accessibilityRole="tab"
              accessibilityState={{ selected }}
              onPress={() => setTab(id)}
              style={{ paddingHorizontal: 14, paddingVertical: 12, borderTopWidth: 3, borderTopColor: selected ? colors.primary : 'transparent' }}
            >
              <Text style={{ fontWeight: selected ? '700' : '400', color: selected ? colors.primary : colors.text }}>{t(label)}</Text>
            </Pressable>
          );
        })}
      </ScrollView>
    </View>
  );
}
