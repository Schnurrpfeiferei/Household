import { randomUUID } from 'expo-crypto';
import { useEffect, useState } from 'react';
import { useTranslation } from 'react-i18next';
import { View } from 'react-native';

import { useHub } from '../data/hub';
import type { Refusal } from '../features/notes';
import type { Space } from '../offline/collection';
import { Button, Field, Text, space as gap, styles } from '../ui/kit';
import { useDock } from '../ui/dock';
import { EmptyCard, RowsCard } from '../ui/parts';
import { BottomSheet } from '../ui/design';
import { SyncNotice } from '../ui/SyncNotice';

const refusalKeys: Record<Refusal, string> = {
  empty: 'error-note-empty',
  title: 'error-note-title',
  text: 'error-note-text',
};

interface Draft {
  row: string | null;
  title: string;
  text: string;
}

export function NotesScreen({ space, open }: { space: Space; open?: string }) {
  const { t } = useTranslation();
  const hub = useHub();
  const notes = hub.notes;
  const [draft, setDraft] = useState<Draft | null>(null);
  const [error, setError] = useState<string | null>(null);
  const { search } = useDock({
    onAdd: () => setDraft({ row: null, title: '', text: '' }),
    searchLabel: t('notes-search'),
    addLabel: t('notes-add'),
  });
  const rows = notes.rows(space, search, hub.offline);
  // Opened from a Library search hit: that note opens at once.
  useEffect(() => {
    const hit = open ? notes.rows(space, '', false).find((n) => n.id === open) : null;
    if (hit) setDraft({ row: hit.id, title: hit.title ?? '', text: hit.text ?? '' });
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [open]);
  const everything = notes.rows(space, '', false).length;

  const close = () => {
    setDraft(null);
    setError(null);
  };

  const save = () => {
    if (!draft) return;
    const fields = { title: draft.title, text: draft.text };
    let refusal: Refusal | null = null;
    if (draft.row === null) refusal = notes.add(space, fields, randomUUID(), Date.now());
    else {
      const target = notes.target(draft.row);
      if (target) refusal = notes.edit(target, fields);
    }
    if (refusal) return setError(t(refusalKeys[refusal]));
    close();
    hub.save();
  };

  return (
    <View style={{ gap: gap.s4 }}>
      <SyncNotice />
      {draft ? (
        <BottomSheet
          visible
          title={draft.row === null ? t('notes-add-heading') : t('notes-edit-heading')}
          onClose={close}
          closeLabel={t('action-close')}
          error={error}
          footer={<Button primary label={draft.row === null ? t('notes-add') : t('notes-save')} onPress={save} />}
        >
          <Field label={t('notes-field-title')} value={draft.title} autoFocus={draft.row === null} onChangeText={(title) => setDraft({ ...draft, title })} />
          <Field label={t('notes-field-text')} value={draft.text} multiline onChangeText={(text) => setDraft({ ...draft, text })} />
        </BottomSheet>
      ) : null}

      <Text style={styles.label}>{t('notes-heading')}</Text>
      {rows.length === 0 ? (
        everything === 0 ? (
          <EmptyCard icon="note" title={t('notes-empty-title')} note={t('notes-empty-note')} />
        ) : (
          <EmptyCard icon="note" title={t('notes-no-match-title')} note={t('notes-no-match-note')} />
        )
      ) : (
        <RowsCard>
          {rows.map((item) => (
            <View key={item.id} style={{ gap: gap.s2 }}>
              <Text style={styles.subheading}>{item.heading}</Text>
              {item.snippet ? <Text style={styles.note}>{item.snippet}</Text> : null}
              <Text style={styles.meta}>
                {[
                  new Intl.DateTimeFormat(hub.formatLocale, { dateStyle: 'medium', timeStyle: 'short' }).format(item.created),
                  item.waiting ? t('notes-waiting') : '',
                ]
                  .filter(Boolean)
                  .join(' · ')}
              </Text>
              <View style={styles.row}>
                <Button
                  small
                  label={t('notes-edit')}
                  a11y={t('notes-edit-label', { heading: item.heading })}
                  onPress={() => setDraft({ row: item.id, title: item.title ?? '', text: item.text ?? '' })}
                />
                <Button
                  small
                  label={t('notes-delete')}
                  a11y={t('notes-delete-label', { heading: item.heading })}
                  onPress={() => {
                    const target = notes.target(item.id);
                    if (target) {
                      notes.remove(target);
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
