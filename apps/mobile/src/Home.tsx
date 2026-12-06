import AsyncStorage from '@react-native-async-storage/async-storage';
import { useEffect, useMemo, useState } from 'react';
import { useTranslation } from 'react-i18next';
import { Pressable, StyleSheet, Text, View } from 'react-native';

import { api, type Household, type User } from './api/client';
import { InventoryScreen } from './inventory/InventoryScreen';
import { sameSpace, type Space } from './inventory/store';
import { InventorySync } from './inventory/sync';

const personal: Space = { kind: 'personal' };

export function Home({
  token,
  user,
  onSignOut,
}: {
  token: string;
  user: User;
  onSignOut: () => void;
}) {
  const { t } = useTranslation();
  const [space, setSpace] = useState<Space>(personal);
  const [households, setHouseholds] = useState<Household[]>([]);

  const sync = useMemo(
    () =>
      new InventorySync(
        {
          items: (since) => api.items(token, since),
          createItem: (create) => api.createItem(token, create),
          updateItem: (id, fields) => api.updateItem(token, id, fields),
          deleteItem: (id) => api.deleteItem(token, id),
        },
        AsyncStorage,
      ),
    [token],
  );

  useEffect(() => {
    let live = true;
    (async () => {
      await sync.load(user.id);
      // Without a connection the copy on this device is all there is.
      try {
        const { households } = await api.households(token);
        if (!live) return;
        setHouseholds(households);
        sync.inventory.householdsAre(households.map((h) => h.id));
      } catch {
        // Offline: keep the households the items were fetched for.
      }
      await sync.persist();
      await sync.sync();
    })();
    return () => {
      live = false;
    };
  }, [sync, token, user.id]);

  // A household that was left no longer has a screen of its own.
  const current = households.some((h) => sameSpace({ kind: 'household', id: h.id }, space)) ? space : personal;

  const spaces: { space: Space; label: string }[] = [
    { space: personal, label: t('space-personal') },
    ...households.map((h) => ({ space: { kind: 'household', id: h.id } as Space, label: h.name })),
  ];

  return (
    <View style={styles.container}>
      <View style={styles.bar}>
        <Text accessibilityRole="header" style={styles.title}>
          {t('app-name')}
        </Text>
        <Pressable accessibilityRole="button" onPress={onSignOut}>
          <Text style={styles.link}>{t('settings-sign-out')}</Text>
        </Pressable>
      </View>
      <View accessibilityLabel={t('space-switch')} style={styles.spaces}>
        {spaces.map(({ space: s, label }) => {
          const selected = sameSpace(s, current);
          return (
            <Pressable
              key={s.kind === 'personal' ? 'personal' : s.id}
              accessibilityRole="button"
              accessibilityState={{ selected }}
              onPress={() => setSpace(s)}
              style={[styles.space, selected && styles.spaceSelected]}
            >
              <Text style={selected ? styles.spaceSelectedText : styles.spaceText}>{label}</Text>
            </Pressable>
          );
        })}
      </View>
      <InventoryScreen sync={sync} space={current} />
    </View>
  );
}

const styles = StyleSheet.create({
  container: { flex: 1, padding: 16, gap: 12 },
  bar: { flexDirection: 'row', justifyContent: 'space-between', alignItems: 'center' },
  title: { fontSize: 28, fontWeight: '600' },
  link: { color: '#0b57d0', padding: 8 },
  spaces: { flexDirection: 'row', flexWrap: 'wrap', gap: 8 },
  space: { borderRadius: 16, borderWidth: 1, borderColor: '#0b57d0', paddingHorizontal: 12, paddingVertical: 6 },
  spaceSelected: { backgroundColor: '#0b57d0' },
  spaceText: { color: '#0b57d0' },
  spaceSelectedText: { color: '#ffffff', fontWeight: '600' },
});
