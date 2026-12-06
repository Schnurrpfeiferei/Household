import { randomUUID } from 'expo-crypto';
import { useEffect, useReducer, useState } from 'react';
import { useTranslation } from 'react-i18next';
import { FlatList, Pressable, StyleSheet, Text, TextInput, View } from 'react-native';

import type { Row, Space } from './store';
import type { InventorySync } from './sync';

const problemKeys = {
  name: 'error-item-name',
  quantity: 'error-item-quantity',
  'too-long': 'error-item-long',
} as const;

interface Draft {
  /** The row being edited, or null for a new item. */
  row: string | null;
  name: string;
  place: string;
  quantity: string;
  note: string;
}

const blank: Draft = { row: null, name: '', place: '', quantity: '1', note: '' };

export function InventoryScreen({ sync, space }: { sync: InventorySync; space: Space }) {
  const { t } = useTranslation();
  const [, redraw] = useReducer((n: number) => n + 1, 0);
  const [query, setQuery] = useState('');
  const [draft, setDraft] = useState<Draft | null>(null);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => sync.subscribe(redraw), [sync]);

  const { rows, total } = sync.inventory.rows(space, query, sync.unreachable);
  const waiting = sync.inventory.queued;

  const save = () => {
    if (!draft) return;
    // A quantity that is not a whole number is refused, not rounded.
    const quantity = /^\d+$/.test(draft.quantity.trim()) ? Number(draft.quantity) : 0;
    const fields = { name: draft.name, place: draft.place, note: draft.note, quantity };
    let problem;
    if (draft.row === null) {
      problem = sync.inventory.add(space, fields, randomUUID());
    } else {
      const target = sync.inventory.target(draft.row);
      if (target) problem = sync.inventory.edit(target, fields);
    }
    if (problem) {
      setError(t(problemKeys[problem]));
      return;
    }
    setError(null);
    setDraft(null);
    void sync.persist().then(() => sync.sync());
  };

  const remove = (row: Row) => {
    const target = sync.inventory.target(row.id);
    if (!target) return;
    sync.inventory.delete(target);
    void sync.persist().then(() => sync.sync());
  };

  const status = sync.unreachable
    ? waiting > 0
      ? t('tasks-sync-offline-waiting', { count: waiting })
      : t('tasks-sync-offline')
    : null;

  return (
    <View style={styles.container}>
      <Text accessibilityRole="header" style={styles.heading}>
        {t('inventory-heading')}
      </Text>
      {status ? <Text style={styles.status}>{status}</Text> : null}

      {draft ? (
        <View style={styles.form}>
          <Text accessibilityRole="header" style={styles.subheading}>
            {draft.row === null ? t('inventory-add-heading') : t('inventory-edit-heading')}
          </Text>
          <Field label={t('inventory-field-name')} value={draft.name} onChange={(name) => setDraft({ ...draft, name })} />
          <Field label={t('inventory-field-place')} value={draft.place} onChange={(place) => setDraft({ ...draft, place })} />
          <Field
            label={t('inventory-field-quantity')}
            value={draft.quantity}
            keyboardType="number-pad"
            onChange={(quantity) => setDraft({ ...draft, quantity })}
          />
          <Field label={t('inventory-field-note')} value={draft.note} onChange={(note) => setDraft({ ...draft, note })} />
          {error ? (
            <Text accessibilityRole="alert" style={styles.error}>
              {error}
            </Text>
          ) : null}
          <View style={styles.actions}>
            <Action label={t('inventory-save')} onPress={save} primary />
            <Action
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
          <Action label={t('inventory-add')} onPress={() => setDraft(blank)} primary />
          <TextInput
            style={styles.input}
            accessibilityLabel={t('inventory-search')}
            placeholder={t('inventory-search')}
            value={query}
            onChangeText={setQuery}
          />
          <FlatList
            data={rows}
            keyExtractor={(row) => row.id}
            ListEmptyComponent={
              <View>
                <Text style={styles.subheading}>
                  {total === 0 ? t('inventory-empty-title') : t('inventory-no-match-title')}
                </Text>
                <Text>{total === 0 ? t('inventory-empty-note') : t('inventory-no-match-note')}</Text>
              </View>
            }
            renderItem={({ item }) => (
              <ItemRow
                row={item}
                onEdit={() =>
                  setDraft({
                    row: item.id,
                    name: item.name,
                    place: item.place ?? '',
                    quantity: String(item.quantity),
                    note: item.note ?? '',
                  })
                }
                onDelete={() => remove(item)}
              />
            )}
          />
        </>
      )}
    </View>
  );
}

function ItemRow({ row, onEdit, onDelete }: { row: Row; onEdit: () => void; onDelete: () => void }) {
  const { t } = useTranslation();
  return (
    <View style={styles.row}>
      <View style={styles.rowText}>
        <Text style={styles.name}>
          {row.name} × {row.quantity}
        </Text>
        {row.place ? <Text>{row.place}</Text> : null}
        {row.note ? <Text style={styles.note}>{row.note}</Text> : null}
      </View>
      <Action label={t('inventory-edit')} a11y={t('inventory-edit-named', { name: row.name })} onPress={onEdit} />
      <Action label={t('inventory-delete')} a11y={t('inventory-delete-named', { name: row.name })} onPress={onDelete} />
    </View>
  );
}

function Field({
  label,
  value,
  onChange,
  keyboardType,
}: {
  label: string;
  value: string;
  onChange: (value: string) => void;
  keyboardType?: 'number-pad';
}) {
  return (
    <View>
      <Text>{label}</Text>
      <TextInput
        style={styles.input}
        accessibilityLabel={label}
        value={value}
        onChangeText={onChange}
        keyboardType={keyboardType}
      />
    </View>
  );
}

function Action({
  label,
  a11y,
  onPress,
  primary,
}: {
  label: string;
  /** The longer name a screen reader says, which starts with the visible label. */
  a11y?: string;
  onPress: () => void;
  primary?: boolean;
}) {
  return (
    <Pressable
      accessibilityRole="button"
      accessibilityLabel={a11y ?? label}
      onPress={onPress}
      style={[styles.action, primary && styles.primary]}
    >
      <Text style={primary ? styles.primaryText : styles.actionText}>{label}</Text>
    </Pressable>
  );
}

const styles = StyleSheet.create({
  container: { flex: 1, gap: 12 },
  heading: { fontSize: 22, fontWeight: '600' },
  subheading: { fontSize: 17, fontWeight: '600' },
  status: { color: '#595959' },
  form: { gap: 12 },
  actions: { flexDirection: 'row', gap: 8 },
  input: { borderWidth: 1, borderColor: '#767676', borderRadius: 8, padding: 10, fontSize: 16 },
  error: { color: '#b00020' },
  row: { flexDirection: 'row', alignItems: 'center', gap: 8, paddingVertical: 8 },
  rowText: { flex: 1 },
  name: { fontSize: 16, fontWeight: '600' },
  note: { color: '#595959' },
  action: { borderRadius: 8, borderWidth: 1, borderColor: '#0b57d0', paddingHorizontal: 12, paddingVertical: 8 },
  actionText: { color: '#0b57d0' },
  primary: { backgroundColor: '#0b57d0' },
  primaryText: { color: '#ffffff', fontWeight: '600' },
});
