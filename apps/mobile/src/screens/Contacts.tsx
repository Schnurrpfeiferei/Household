import { randomUUID } from 'expo-crypto';
import { useState } from 'react';
import { useTranslation } from 'react-i18next';
import { Fragment } from 'react';
import { Linking, View } from 'react-native';

import { useHub } from '../data/hub';
import { callLink, emailLink, type Problem } from '../features/contacts';
import type { Space } from '../offline/collection';
import { Button, Empty, ErrorText, Field, Heading, Text, TextInput, styles } from '../ui/kit';
import { SyncNotice } from '../ui/SyncNotice';

const problemKeys: Record<Problem, string> = {
  name: 'error-contact-name',
  'too-long': 'error-contact-long',
  phone: 'error-contact-phone',
  email: 'error-contact-email',
};

interface Draft {
  row: string | null;
  name: string;
  role: string;
  phone: string;
  email: string;
  note: string;
}

const blank: Draft = { row: null, name: '', role: '', phone: '', email: '', note: '' };

export function ContactsScreen({ space }: { space: Space }) {
  const { t } = useTranslation();
  const hub = useHub();
  const contacts = hub.contacts;
  const [query, setQuery] = useState('');
  const [draft, setDraft] = useState<Draft | null>(null);
  const [error, setError] = useState<string | null>(null);
  const { rows, total } = contacts.rows(space, query, hub.offline);

  const save = () => {
    if (!draft) return;
    const { row, ...fields } = draft;
    let problem: Problem | null = null;
    if (row === null) problem = contacts.add(space, fields, randomUUID());
    else {
      const target = contacts.target(row);
      if (target) problem = contacts.edit(target, fields);
    }
    if (problem) return setError(t(problemKeys[problem]));
    setError(null);
    setDraft(null);
    hub.save();
  };

  const set = (patch: Partial<Draft>) => setDraft({ ...draft!, ...patch });

  return (
    <View style={styles.grow}>
      <Heading>{t('contacts-heading')}</Heading>
      <SyncNotice />
      {draft ? (
        <View style={{ gap: 12 }}>
          <Heading small>{draft.row === null ? t('contacts-add-heading') : t('contacts-edit-heading')}</Heading>
          <Field label={t('contacts-field-name')} value={draft.name} onChangeText={(name) => set({ name })} />
          <Field label={t('contacts-field-role')} value={draft.role} onChangeText={(role) => set({ role })} />
          <Field label={t('contacts-field-phone')} value={draft.phone} keyboardType="phone-pad" onChangeText={(phone) => set({ phone })} />
          <Field
            label={t('contacts-field-email')}
            value={draft.email}
            keyboardType="email-address"
            autoCapitalize="none"
            onChangeText={(email) => set({ email })}
          />
          <Field label={t('contacts-field-note')} value={draft.note} multiline onChangeText={(note) => set({ note })} />
          {error ? <ErrorText>{error}</ErrorText> : null}
          <View style={styles.row}>
            <Button primary label={t('contacts-save')} onPress={save} />
            <Button
              label={t('contacts-cancel')}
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
            <Button primary label={t('contacts-add')} onPress={() => setDraft(blank)} />
          </View>
          <TextInput
            style={styles.input}
            accessibilityLabel={t('contacts-search')}
            placeholder={t('contacts-search')}
            value={query}
            onChangeText={setQuery}
          />
          {rows.length === 0 ? (
            total === 0 ? (
                <Empty title={t('contacts-empty-title')} note={t('contacts-empty-note')} />
              ) : (
                <Empty title={t('contacts-no-match-title')} note={t('contacts-no-match-note')} />
              )
          ) : (
            rows.map((item) => <Fragment key={item.id}>{(({ item }) => {
              const c = item.contact;
              return (
                <View style={[styles.card, { marginVertical: 4 }]}>
                  <Text style={styles.name}>{c.name}</Text>
                  {c.role ? <Text>{c.role}</Text> : null}
                  {c.phone ? <Text>{c.phone}</Text> : null}
                  {c.email ? <Text>{c.email}</Text> : null}
                  {c.note ? <Text style={styles.muted}>{c.note}</Text> : null}
                  {item.waiting ? <Text style={styles.muted}>{t('tasks-waiting')}</Text> : null}
                  <View style={styles.row}>
                    {c.phone ? (
                      <Button
                        label={t('contacts-call-short')}
                        a11y={t('contacts-call', { name: c.name })}
                        onPress={() => void Linking.openURL(callLink(c.phone!))}
                      />
                    ) : null}
                    {c.email ? (
                      <Button
                        label={t('contacts-write-short')}
                        a11y={t('contacts-write', { name: c.name })}
                        onPress={() => void Linking.openURL(emailLink(c.email!))}
                      />
                    ) : null}
                    <Button
                      label={t('contacts-edit')}
                      a11y={t('contacts-edit-named', { name: c.name })}
                      onPress={() =>
                        setDraft({
                          row: item.id,
                          name: c.name,
                          role: c.role ?? '',
                          phone: c.phone ?? '',
                          email: c.email ?? '',
                          note: c.note ?? '',
                        })
                      }
                    />
                    <Button
                      label={t('contacts-delete')}
                      a11y={t('contacts-delete-named', { name: c.name })}
                      onPress={() => {
                        const target = contacts.target(item.id);
                        if (target) {
                          contacts.remove(target);
                          hub.save();
                        }
                      }}
                    />
                  </View>
                </View>
              );
            })({ item })}</Fragment>)
          )}
        </>
      )}
    </View>
  );
}
