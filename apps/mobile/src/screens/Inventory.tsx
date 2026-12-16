import { randomUUID } from 'expo-crypto';
import { useState } from 'react';
import { useTranslation } from 'react-i18next';
import { View } from 'react-native';

import { useHub } from '../data/hub';
import type { Problem } from '../features/inventory';
import type { Space } from '../offline/collection';
import { Button, Field, Text, space as gap, styles } from '../ui/kit';
import { useDock } from '../ui/dock';
import { Dialog, EmptyCard, RowsCard } from '../ui/parts';
import { SyncNotice } from '../ui/SyncNotice';

const problemKeys: Record<Problem, string> = {
  name: 'error-item-name',
  quantity: 'error-item-quantity',
  'too-long': 'error-item-long',
};

interface Draft {
  row: string | null;
  name: string;
  place: string;
  quantity: string;
  note: string;
}

const blank: Draft = { row: null, name: '', place: '', quantity: '1', note: '' };

export function InventoryScreen({ space }: { space: Space }) {
  const { t } = useTranslation();
  const hub = useHub();
  const inventory = hub.inventory;
  const [draft, setDraft] = useState<Draft | null>(null);
  const [error, setError] = useState<string | null>(null);
  const { search } = useDock({ onAdd: () => setDraft(blank), searchLabel: t('inventory-search'), addLabel: t('inventory-add') });
  const { rows, total } = inventory.rows(space, search, hub.offline);

  const close = () => {
    setDraft(null);
    setError(null);
  };

  const save = () => {
    if (!draft) return;
    // A quantity that is not a whole number is refused, not rounded.
    const quantity = /^\d+$/.test(draft.quantity.trim()) ? Number(draft.quantity) : 0;
    const fields = { name: draft.name, place: draft.place, note: draft.note, quantity };
    let problem: Problem | null = null;
    if (draft.row === null) problem = inventory.add(space, fields, randomUUID());
    else {
      const target = inventory.target(draft.row);
      if (target) problem = inventory.edit(target, fields);
    }
    if (problem) return setError(t(problemKeys[problem]));
    close();
    hub.save();
  };

  const optional = (key: string) => t('profile-optional', { label: t(key) });

  return (
    <View style={{ gap: gap.s4 }}>
      <SyncNotice />
      <Dialog
        visible={draft !== null}
        title={draft?.row === null ? t('inventory-add-heading') : t('inventory-edit-heading')}
        error={error}
        onClose={close}
      >
        {draft ? (
          <>
            <Field label={t('inventory-field-name')} value={draft.name} onChangeText={(name) => setDraft({ ...draft, name })} />
            <Field label={optional('inventory-field-place')} value={draft.place} onChangeText={(place) => setDraft({ ...draft, place })} />
            <Field
              label={t('inventory-field-quantity')}
              value={draft.quantity}
              keyboardType="number-pad"
              onChangeText={(quantity) => setDraft({ ...draft, quantity })}
            />
            <Field label={optional('inventory-field-note')} value={draft.note} onChangeText={(note) => setDraft({ ...draft, note })} />
            <View style={styles.row}>
              <Button primary label={draft.row === null ? t('inventory-add') : t('inventory-save')} onPress={save} />
              <Button outline label={t('inventory-cancel')} onPress={close} />
            </View>
          </>
        ) : null}
      </Dialog>

      <Text style={styles.label}>{t('inventory-heading')}</Text>
      {rows.length === 0 ? (
        total === 0 ? (
          <EmptyCard icon="home" title={t('inventory-empty-title')} note={t('inventory-empty-note')} />
        ) : (
          <EmptyCard icon="home" title={t('inventory-no-match-title')} note={t('inventory-no-match-note')} />
        )
      ) : (
        <RowsCard>
          {rows.map((item) => (
            <View key={item.id} style={{ gap: gap.s2 }}>
              <Text style={styles.subheading}>{item.quantity > 1 ? `${item.name} · ×${item.quantity}` : item.name}</Text>
              {[item.place, item.note].filter(Boolean).map((line) => (
                <Text key={line} style={styles.note}>
                  {line}
                </Text>
              ))}
              {item.waiting ? <Text style={styles.meta}>{t('tasks-waiting')}</Text> : null}
              <View style={styles.row}>
                <Button
                  small
                  label={t('inventory-edit')}
                  a11y={t('inventory-edit-named', { name: item.name })}
                  onPress={() => setDraft({ row: item.id, name: item.name, place: item.place ?? '', quantity: String(item.quantity), note: item.note ?? '' })}
                />
                <Button
                  small
                  label={t('inventory-delete')}
                  a11y={t('inventory-delete-named', { name: item.name })}
                  onPress={() => {
                    const target = inventory.target(item.id);
                    if (target) {
                      inventory.remove(target);
                      hub.save();
                    }
                  }}
                />
              </View>
            </View>
          ))}
        </RowsCard>
      )}
    </View>
  );
}
