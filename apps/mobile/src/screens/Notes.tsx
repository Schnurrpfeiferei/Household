import { randomUUID } from 'expo-crypto';
import { useState } from 'react';
import { useTranslation } from 'react-i18next';
import { Fragment } from 'react';
import { View } from 'react-native';

import { useHub } from '../data/hub';
import type { Refusal } from '../features/notes';
import type { Space } from '../offline/collection';
import { Button, Empty, ErrorText, Field, Heading, Text, TextInput, styles } from '../ui/kit';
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

export function NotesScreen({ space }: { space: Space }) {
  const { t, i18n } = useTranslation();
  const hub = useHub();
  const notes = hub.notes;
  const [search, setSearch] = useState('');
  const [draft, setDraft] = useState<Draft | null>(null);
  const [error, setError] = useState<string | null>(null);
  const rows = notes.rows(space, search, hub.offline);
  const everything = notes.rows(space, '', false).length;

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
    setError(null);
    setDraft(null);
    hub.save();
  };

  return (
    <View style={styles.grow}>
      <Heading>{t('notes-heading')}</Heading>
      <SyncNotice />
      {draft ? (
        <View style={{ gap: 12 }}>
          <Heading small>{draft.row === null ? t('notes-add-heading') : t('notes-edit-heading')}</Heading>
          <Field label={t('notes-field-title')} value={draft.title} onChangeText={(title) => setDraft({ ...draft, title })} />
          <Field label={t('notes-field-text')} value={draft.text} multiline onChangeText={(text) => setDraft({ ...draft, text })} />
          {error ? <ErrorText>{error}</ErrorText> : null}
          <View style={styles.row}>
            <Button primary label={t('notes-save')} onPress={save} />
            <Button
              label={t('notes-cancel')}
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
            <Button primary label={t('notes-add')} onPress={() => setDraft({ row: null, title: '', text: '' })} />
          </View>
          <TextInput
            style={styles.input}
            accessibilityLabel={t('notes-search')}
            placeholder={t('notes-search')}
            value={search}
            onChangeText={setSearch}
          />
          {rows.length === 0 ? (
            everything === 0 ? (
                <Empty title={t('notes-empty-title')} note={t('notes-empty-note')} />
              ) : (
                <Empty title={t('notes-no-match-title')} note={t('notes-no-match-note')} />
              )
          ) : (
            rows.map((item) => <Fragment key={item.id}>{(({ item }) => (
              <View style={[styles.card, { marginVertical: 4 }]}>
                <Text style={styles.name}>{item.heading}</Text>
                {item.snippet ? <Text>{item.snippet}</Text> : null}
                <Text style={styles.muted}>
                  {new Intl.DateTimeFormat(hub.formatLocale, { dateStyle: 'medium', timeStyle: 'short' }).format(item.created)}
                </Text>
                {item.waiting ? <Text style={styles.muted}>{t('notes-waiting')}</Text> : null}
                <View style={styles.row}>
                  <Button
                    label={t('notes-edit')}
                    a11y={t('notes-edit-label', { heading: item.heading })}
                    onPress={() => setDraft({ row: item.id, title: item.title ?? '', text: item.text ?? '' })}
                  />
                  <Button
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
            ))({ item })}</Fragment>)
          )}
        </>
      )}
    </View>
  );
}
