// The pantry: staples that recipes leave off shopping lists. It lives on the
// server, so it needs a connection.

import { useCallback, useEffect, useState } from 'react';
import { useTranslation } from 'react-i18next';
import { View } from 'react-native';

import { request } from '../api/client';
import { describe } from '../api/errors';
import { useHub } from '../data/hub';
import { addStaple, loadPantry, removeStaple, resetPantry, sorted, tidyStaple, type Staple } from '../features/pantry';
import type { Space } from '../offline/collection';
import { useDock } from '../ui/dock';
import { Button, Field, Text, space as gap, styles } from '../ui/kit';
import { Confirm, Dialog, EmptyCard, IconAction, RowsCard } from '../ui/parts';

export function PantryScreen({ space }: { space: Space }) {
  const { t, i18n } = useTranslation();
  const hub = useHub();
  const [staples, setStaples] = useState<Staple[] | null>(null);
  const [name, setName] = useState('');
  const [adding, setAdding] = useState(false);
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

  // Adding and resetting are the screen's bottom actions, like on every other list; the tab
  // bar's + stays the only round add button (#190, #308).
  useDock(
    hub.offline
      ? {}
      : {
          onAdd: () => setAdding(true),
          addLabel: t('pantry-add-staple'),
          actions: [{ key: 'reset', label: t('pantry-reset'), icon: 'undo', onPress: () => setResetting(true) }],
        },
  );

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
        setAdding(false);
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
      <Dialog
        visible={adding}
        title={t('pantry-add-heading')}
        error={adding ? message : null}
        onClose={() => {
          setAdding(false);
          setMessage(null);
        }}
        footer={<Button primary label={t('pantry-add')} onPress={add} />}
      >
        <Field label={t('pantry-field-name')} value={name} autoFocus onChangeText={setName} onSubmitEditing={add} returnKeyType="done" />
        <Text style={styles.note}>{t('pantry-intro')}</Text>
      </Dialog>
      <Text style={styles.note}>{t('pantry-intro-short')}</Text>
      {message && !adding ? <Text accessibilityRole="alert" style={styles.note}>{message}</Text> : null}
      {staples === null ? null : staples.length === 0 ? (
        <EmptyCard icon="pantry" title={t('pantry-empty-title')} note={t('pantry-empty-note')} />
      ) : (
        <RowsCard>
          {sorted(staples).map((s) => (
            <View key={s.id} style={{ flexDirection: 'row', alignItems: 'center', gap: gap.s2 }}>
              <Text style={{ flex: 1 }}>{s.name}</Text>
              <IconAction icon="trash" label={t('pantry-remove-named', { name: s.name })} onPress={() => void removeStaple(request, s.id).then(load).catch(fail)} />
            </View>
          ))}
        </RowsCard>
      )}
    </View>
  );
}
