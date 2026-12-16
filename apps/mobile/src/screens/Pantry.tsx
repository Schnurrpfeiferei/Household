// The pantry: staples that recipes leave off shopping lists. It lives on the
// server, so it needs a connection.

import { useCallback, useEffect, useState } from 'react';
import { useTranslation } from 'react-i18next';
import { Pressable, View } from 'react-native';

import { request } from '../api/client';
import { describe } from '../api/errors';
import { useHub } from '../data/hub';
import { addStaple, loadPantry, removeStaple, resetPantry, sorted, tidyStaple, type Staple } from '../features/pantry';
import type { Space } from '../offline/collection';
import { Icon, Text, TextInput, colors, radius, size, space as gap, styles } from '../ui/kit';
import { Confirm, EmptyCard, RowsCard } from '../ui/parts';

export function PantryScreen({ space }: { space: Space }) {
  const { t, i18n } = useTranslation();
  const hub = useHub();
  const [staples, setStaples] = useState<Staple[] | null>(null);
  const [name, setName] = useState('');
  const [message, setMessage] = useState<string | null>(null);
  const [resetting, setResetting] = useState(false);
  const language = i18n.language;
  const spaceKey = space.kind === 'household' ? `h${space.id}` : 'p';

  const fail = (error: unknown) => setMessage(describe(error, t, 'pantry-failed'));

  const load = useCallback(() => {
    setMessage(null);
    loadPantry(request, space, language)
      .then(setStaples)
      .catch((error) => {
        setStaples(null);
        setMessage(describe(error, t, 'pantry-failed'));
      });
    // The space is stood for by its key.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [spaceKey, language, t]);

  useEffect(() => {
    setStaples(null);
    if (!hub.offline) load();
  }, [load, hub.offline]);

  if (hub.offline) {
    return (
      <View style={{ gap: gap.s4 }}>
        <EmptyCard icon="pantry" title={t('pantry-offline-title')} note={t('pantry-offline-note')} />
      </View>
    );
  }

  const add = () => {
    const tidy = tidyStaple(name);
    if (!tidy) return setMessage(t('error-pantry-name'));
    setMessage(null);
    addStaple(request, space, tidy, language)
      .then(() => {
        setName('');
        load();
      })
      .catch(fail);
  };

  return (
    <View style={{ gap: gap.s4 }}>
      <Confirm
        visible={resetting}
        title={t('pantry-reset-title')}
        note={t('pantry-reset-note')}
        confirm={t('pantry-reset')}
        cancel={t('pantry-cancel')}
        onConfirm={() => {
          setResetting(false);
          resetPantry(request, space, language).then(setStaples).catch(fail);
        }}
        onClose={() => setResetting(false)}
      />
      {/* One line of note, one field with its add button, a tidy list, reset at the end (#219). */}
      <Text style={styles.note}>{t('pantry-intro-short')}</Text>
      <View style={{ flexDirection: 'row', alignItems: 'center', gap: gap.s2 }}>
        <View style={{ flex: 1 }}>
          <TextInput
            accessibilityLabel={t('pantry-field-name')}
            placeholder={t('pantry-field-name')}
            value={name}
            onChangeText={setName}
            onSubmitEditing={add}
            returnKeyType="done"
            style={styles.input}
          />
        </View>
        <Pressable
          accessibilityRole="button"
          accessibilityLabel={t('pantry-add')}
          onPress={add}
          style={({ pressed }) => ({ width: size.control, height: size.control, borderRadius: radius.pill, alignItems: 'center', justifyContent: 'center', backgroundColor: colors.inverse, transform: [{ scale: pressed ? 0.94 : 1 }] })}
        >
          <Icon name="plus" size={22} color={colors['on-inverse']} />
        </Pressable>
      </View>
      {message ? <Text accessibilityRole="alert" style={styles.note}>{message}</Text> : null}
      {staples === null ? null : staples.length === 0 ? (
        <EmptyCard icon="pantry" title={t('pantry-empty-title')} note={t('pantry-empty-note')} />
      ) : (
        <RowsCard>
          {sorted(staples).map((s) => (
            <View key={s.id} style={{ flexDirection: 'row', alignItems: 'center', gap: gap.s2 }}>
              <Text style={{ flex: 1 }}>{s.name}</Text>
              <Pressable
                accessibilityRole="button"
                accessibilityLabel={t('pantry-remove-named', { name: s.name })}
                onPress={() => removeStaple(request, s.id).then(load).catch(fail)}
                hitSlop={6}
                style={({ pressed }) => ({ width: 36, height: 36, borderRadius: 18, alignItems: 'center', justifyContent: 'center', backgroundColor: pressed ? colors.sunken : 'transparent' })}
              >
                <Icon name="close" size={16} color={colors['ink-soft']} />
              </Pressable>
            </View>
          ))}
        </RowsCard>
      )}
      <Pressable accessibilityRole="button" onPress={() => setResetting(true)} hitSlop={10} style={{ alignSelf: 'center', paddingVertical: gap.s2 }}>
        <Text style={[styles.label, { color: colors['ink-soft'], textDecorationLine: 'underline' }]}>{t('pantry-reset')}</Text>
      </Pressable>
      <Text style={[styles.meta, { textAlign: 'center' }]}>{t('pantry-intro')}</Text>
    </View>
  );
}
