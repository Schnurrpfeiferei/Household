import { randomUUID } from 'expo-crypto';
import { useState } from 'react';
import { useTranslation } from 'react-i18next';
import { Fragment } from 'react';
import { View } from 'react-native';

import { useHub } from '../data/hub';
import type { Problem } from '../features/inventory';
import type { Space } from '../offline/collection';
import { Button, Empty, ErrorText, Field, Heading, Text, TextInput, colors, styles } from '../ui/kit';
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
  const [query, setQuery] = useState('');
  const [draft, setDraft] = useState<Draft | null>(null);
  const [error, setError] = useState<string | null>(null);

  const { rows, total } = inventory.rows(space, query, hub.offline);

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
    setError(null);
    setDraft(null);
    hub.save();
  };

  return (
    <View style={styles.grow}>
      <Heading>{t('inventory-heading')}</Heading>
      <SyncNotice />
      {draft ? (
        <View style={{ gap: 12 }}>
          <Heading small>{draft.row === null ? t('inventory-add-heading') : t('inventory-edit-heading')}</Heading>
          <Field label={t('inventory-field-name')} value={draft.name} onChangeText={(name) => setDraft({ ...draft, name })} />
          <Field label={t('inventory-field-place')} value={draft.place} onChangeText={(place) => setDraft({ ...draft, place })} />
          <Field
            label={t('inventory-field-quantity')}
            value={draft.quantity}
            keyboardType="number-pad"
            onChangeText={(quantity) => setDraft({ ...draft, quantity })}
          />
          <Field label={t('inventory-field-note')} value={draft.note} onChangeText={(note) => setDraft({ ...draft, note })} />
          {error ? <ErrorText>{error}</ErrorText> : null}
          <View style={styles.row}>
            <Button primary label={t('inventory-save')} onPress={save} />
            <Button
              label={t('inventory-cancel')}
              onPress={() => {
                setDraft(null);
                setError(null);
              }}
            />
          </View>
        </View>
      ) : (
        <>
          <View style={styles.row}>
            <Button primary label={t('inventory-add')} onPress={() => setDraft(blank)} />
          </View>
          <TextInput
            style={styles.input}
            accessibilityLabel={t('inventory-search')}
            placeholder={t('inventory-search')}
            value={query}
            onChangeText={setQuery}
          />
          {rows.length === 0 ? (
            total === 0 ? (
                <Empty title={t('inventory-empty-title')} note={t('inventory-empty-note')} />
              ) : (
                <Empty title={t('inventory-no-match-title')} note={t('inventory-no-match-note')} />
              )
          ) : (
            rows.map((item) => <Fragment key={item.id}>{(({ item }) => (
              <View style={[styles.row, { paddingVertical: 8 }]}>
                <View style={styles.grow}>
                  <Text style={styles.name}>
                    {item.name} × {item.quantity}
                  </Text>
                  {item.place ? <Text>{item.place}</Text> : null}
                  {item.note ? <Text style={{ color: colors.muted }}>{item.note}</Text> : null}
                  {item.waiting ? <Text style={styles.muted}>{t('tasks-waiting')}</Text> : null}
                </View>
                <Button
                  label={t('inventory-edit')}
                  a11y={t('inventory-edit-named', { name: item.name })}
                  onPress={() =>
                    setDraft({
                      row: item.id,
                      name: item.name,
                      place: item.place ?? '',
                      quantity: String(item.quantity),
                      note: item.note ?? '',
                    })
                  }
                />
                <Button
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
            ))({ item })}</Fragment>)
          )}
        </>
      )}
    </View>
  );
}
