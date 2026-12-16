import { randomUUID } from 'expo-crypto';
import { useState } from 'react';
import { useTranslation } from 'react-i18next';
import { Linking, View } from 'react-native';

import { useHub } from '../data/hub';
import { callLink, emailLink, type Problem } from '../features/contacts';
import type { Space } from '../offline/collection';
import { Button, Field, Text, space as gap, styles } from '../ui/kit';
import { useDock } from '../ui/dock';
import { Dialog, EmptyCard, RowsCard } from '../ui/parts';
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
  const [draft, setDraft] = useState<Draft | null>(null);
  const [error, setError] = useState<string | null>(null);
  const { search } = useDock({ onAdd: () => setDraft(blank), searchLabel: t('contacts-search'), addLabel: t('contacts-add') });
  const { rows, total } = contacts.rows(space, search, hub.offline);

  const close = () => {
    setDraft(null);
    setError(null);
  };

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
    close();
    hub.save();
  };

  const set = (patch: Partial<Draft>) => setDraft({ ...draft!, ...patch });
  const optional = (key: string) => t('profile-optional', { label: t(key) });

  return (
    <View style={{ gap: gap.s4 }}>
      <SyncNotice />
      <Dialog
        visible={draft !== null}
        title={draft?.row === null ? t('contacts-add-heading') : t('contacts-edit-heading')}
        error={error}
        onClose={close}
      >
        {draft ? (
          <>
            <Field label={t('contacts-field-name')} value={draft.name} onChangeText={(name) => set({ name })} />
            <Field label={optional('contacts-field-role')} value={draft.role} onChangeText={(role) => set({ role })} />
            <Field label={optional('contacts-field-phone')} value={draft.phone} keyboardType="phone-pad" onChangeText={(phone) => set({ phone })} />
            <Field
              label={optional('contacts-field-email')}
              value={draft.email}
              keyboardType="email-address"
              autoCapitalize="none"
              onChangeText={(email) => set({ email })}
            />
            <Field label={optional('contacts-field-note')} value={draft.note} onChangeText={(note) => set({ note })} />
            <View style={styles.row}>
              <Button primary label={draft.row === null ? t('contacts-add') : t('contacts-save')} onPress={save} />
              <Button outline label={t('contacts-cancel')} onPress={close} />
            </View>
          </>
        ) : null}
      </Dialog>

      <Text style={styles.label}>{t('contacts-heading')}</Text>
      {rows.length === 0 ? (
        total === 0 ? (
          <EmptyCard icon="profile" title={t('contacts-empty-title')} note={t('contacts-empty-note')} />
        ) : (
          <EmptyCard icon="profile" title={t('contacts-no-match-title')} note={t('contacts-no-match-note')} />
        )
      ) : (
        <RowsCard>
          {rows.map((item) => {
            const c = item.contact;
            return (
              <View key={item.id} style={{ gap: gap.s2 }}>
                <Text style={styles.subheading}>{c.role ? `${c.name} · ${c.role}` : c.name}</Text>
                {[c.phone, c.email, c.note].filter(Boolean).map((line) => (
                  <Text key={line} style={styles.note}>
                    {line}
                  </Text>
                ))}
                {item.waiting ? <Text style={styles.meta}>{t('tasks-waiting')}</Text> : null}
                <View style={styles.row}>
                  {c.phone ? (
                    <Button outline small label={t('contacts-call-short')} a11y={t('contacts-call', { name: c.name })} onPress={() => void Linking.openURL(callLink(c.phone!))} />
                  ) : null}
                  {c.email ? (
                    <Button outline small label={t('contacts-write-short')} a11y={t('contacts-write', { name: c.name })} onPress={() => void Linking.openURL(emailLink(c.email!))} />
                  ) : null}
                  <Button
                    small
                    label={t('contacts-edit')}
                    a11y={t('contacts-edit-named', { name: c.name })}
                    onPress={() => setDraft({ row: item.id, name: c.name, role: c.role ?? '', phone: c.phone ?? '', email: c.email ?? '', note: c.note ?? '' })}
                  />
                  <Button
                    small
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
          })}
        </RowsCard>
      )}
    </View>
  );
}
