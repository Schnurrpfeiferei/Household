import { randomUUID } from 'expo-crypto';
import { useState } from 'react';
import { useTranslation } from 'react-i18next';
import { Linking, View } from 'react-native';

import { useHub } from '../data/hub';
import type { Refusal } from '../features/wishlist';
import type { Space } from '../offline/collection';
import { Button, Choice, Field, Text, space as gap, styles } from '../ui/kit';
import { useDock } from '../ui/dock';
import { CheckRow, Confirm, Dialog, EmptyCard, RowsCard } from '../ui/parts';
import { SyncNotice } from '../ui/SyncNotice';

const refusalKeys: Record<Refusal, string> = {
  title: 'error-wish-title',
  'too-long': 'error-wish-long',
  link: 'error-wish-link',
  person: 'error-wish-person',
};

interface WishDraft {
  row: string | null;
  title: string;
  note: string;
  link: string;
  person: string;
  got: boolean;
}

interface PersonDraft {
  row: string | null;
  name: string;
}

const NONE = '';

export function WishlistScreen({ space }: { space: Space }) {
  const { t } = useTranslation();
  const hub = useHub();
  const { people, wishes } = hub;
  const [wish, setWish] = useState<WishDraft | null>(null);
  const [person, setPerson] = useState<PersonDraft | null>(null);
  const [asking, setAsking] = useState<{ row: string; name: string; count: number } | null>(null);
  const [error, setError] = useState<string | null>(null);
  const { search } = useDock({
    onAdd: () => setWish({ row: null, title: '', note: '', link: '', person: NONE, got: false }),
    searchLabel: t('wishlist-search'),
    addLabel: t('wishlist-add'),
  });
  const sections = wishes.sections(space, search, hub.offline);
  const everyone = sections.length === 0 && search.trim() === '';
  const choices = [
    { value: NONE, label: t('wishlist-person-none') },
    ...people
      .entries()
      .filter((e) => e.data.space.kind === space.kind && (space.kind === 'personal' || (e.data.space.kind === 'household' && e.data.space.id === space.id)))
      .map((e) => ({ value: 'server' in e.target ? `s${e.target.server}` : `l${e.target.local}`, label: e.data.name })),
  ];

  const closeWish = () => {
    setWish(null);
    setError(null);
  };
  const closePerson = () => {
    setPerson(null);
    setError(null);
  };

  const saveWish = () => {
    if (!wish) return;
    const fields = { title: wish.title, note: wish.note, link: wish.link, got: wish.got };
    const who = wish.person === NONE ? null : wish.person;
    let refusal: Refusal | null = null;
    if (wish.row === null) refusal = wishes.add(space, fields, who, randomUUID());
    else {
      const target = wishes.target(wish.row);
      if (target) refusal = wishes.edit(target, space, fields, who);
    }
    if (refusal) return setError(t(refusalKeys[refusal]));
    closeWish();
    hub.save();
  };

  const savePerson = () => {
    if (!person) return;
    let refusal: Refusal | null = null;
    if (person.row === null) refusal = people.add(space, person.name, randomUUID());
    else {
      const target = people.target(person.row);
      if (target) refusal = people.rename(target, person.name);
    }
    if (refusal) return setError(t(refusalKeys[refusal]));
    closePerson();
    hub.save();
  };

  const deletePerson = () => {
    if (!asking) return;
    const target = people.target(asking.row);
    if (target) people.remove(target);
    setAsking(null);
    hub.save();
  };

  const optional = (key: string) => t('profile-optional', { label: t(key) });

  return (
    <View style={{ gap: gap.s4 }}>
      <SyncNotice />
      <Dialog visible={wish !== null} title={wish?.row === null ? t('wishlist-add-heading') : t('wishlist-edit-heading')} error={error} onClose={closeWish}>
        {wish ? (
          <>
            <Field label={t('wishlist-field-title')} value={wish.title} onChangeText={(title) => setWish({ ...wish, title })} />
            <Field label={optional('wishlist-field-note')} value={wish.note} onChangeText={(note) => setWish({ ...wish, note })} />
            <Field
              label={optional('wishlist-field-link')}
              value={wish.link}
              autoCapitalize="none"
              keyboardType="url"
              onChangeText={(link) => setWish({ ...wish, link })}
            />
            {choices.length > 1 ? (
              <Choice label={t('wishlist-field-person')} value={wish.person} options={choices} onChange={(who) => setWish({ ...wish, person: who })} />
            ) : null}
            <View style={styles.row}>
              <Button primary label={wish.row === null ? t('wishlist-add') : t('wishlist-save')} onPress={saveWish} />
              <Button outline label={t('wishlist-cancel')} onPress={closeWish} />
            </View>
          </>
        ) : null}
      </Dialog>
      <Dialog
        visible={person !== null}
        title={person?.row === null ? t('wishlist-person-add-heading') : t('wishlist-person-edit-heading')}
        error={error}
        onClose={closePerson}
      >
        {person ? (
          <>
            <Field label={t('wishlist-person-name')} value={person.name} onChangeText={(name) => setPerson({ ...person, name })} />
            <View style={styles.row}>
              <Button primary label={t('wishlist-save')} onPress={savePerson} />
              <Button outline label={t('wishlist-cancel')} onPress={closePerson} />
            </View>
          </>
        ) : null}
      </Dialog>
      <Confirm
        visible={asking !== null}
        title={t('wishlist-person-delete-title', { name: asking?.name ?? '' })}
        note={t('wishlist-person-delete-note', { count: asking?.count ?? 0 })}
        confirm={t('wishlist-delete')}
        cancel={t('wishlist-cancel')}
        onConfirm={deletePerson}
        onClose={() => setAsking(null)}
      />

      <View style={[styles.row, { justifyContent: 'space-between' }]}>
        <Text style={styles.label}>{t('wishlist-heading')}</Text>
        <Button small outline label={t('wishlist-person-add')} onPress={() => setPerson({ row: null, name: '' })} />
      </View>
      {sections.length === 0 ? (
        everyone ? (
          <EmptyCard icon="star" title={t('wishlist-empty-title')} note={t('wishlist-empty-note')} />
        ) : (
          <EmptyCard icon="star" title={t('wishlist-no-match-title')} note={t('wishlist-no-match-note')} />
        )
      ) : (
        sections.map((section) => (
          <View key={section.person ?? 'none'} style={{ gap: gap.s2 }}>
            <View style={[styles.row, { justifyContent: 'space-between' }]}>
              <Text accessibilityRole="header" style={styles.subheading}>
                {section.name ?? t('wishlist-no-person')}
              </Text>
              {section.person !== null && section.name !== null ? (
                <View style={styles.row}>
                  <Button
                    small
                    label={t('wishlist-edit')}
                    a11y={t('wishlist-person-rename-named', { name: section.name })}
                    onPress={() => setPerson({ row: section.person, name: section.name ?? '' })}
                  />
                  <Button
                    small
                    label={t('wishlist-delete')}
                    a11y={t('wishlist-person-delete-named', { name: section.name })}
                    onPress={() =>
                      setAsking({ row: section.person!, name: section.name!, count: wishes.countFor(section.person!) })
                    }
                  />
                </View>
              ) : null}
            </View>
            {section.wishes.length === 0 ? (
              <EmptyCard icon="star" title={t('wishlist-person-empty')} />
            ) : (
              <RowsCard>
                {section.wishes.map((w) => (
                  <View key={w.id} style={{ gap: gap.s2 }}>
                    <CheckRow
                      checked={w.got}
                      title={w.title}
                      label={t(w.got ? 'wishlist-got-undo' : 'wishlist-got-do', { title: w.title })}
                      onPress={() => {
                        const target = wishes.target(w.id);
                        if (target) {
                          wishes.setGot(target, !w.got);
                          hub.save();
                        }
                      }}
                    />
                    {w.note ? <Text style={styles.note}>{w.note}</Text> : null}
                    {w.waiting ? <Text style={styles.meta}>{t('tasks-waiting')}</Text> : null}
                    <View style={styles.row}>
                      {w.link ? (
                        <Button
                          small
                          outline
                          label={t('wishlist-open-link')}
                          a11y={t('wishlist-open-link-named', { title: w.title })}
                          onPress={() => void Linking.openURL(w.link!)}
                        />
                      ) : null}
                      <Button
                        small
                        label={t('wishlist-edit')}
                        a11y={t('wishlist-edit-named', { title: w.title })}
                        onPress={() => {
                          const entry = wishes.entries().find((e) => 'server' in e.target ? `s${e.target.server}` === w.id : `l${e.target.local}` === w.id);
                          setWish({
                            row: w.id,
                            title: w.title,
                            note: w.note ?? '',
                            link: w.link ?? '',
                            person: section.person ?? NONE,
                            got: entry?.data.got ?? w.got,
                          });
                        }}
                      />
                      <Button
                        small
                        label={t('wishlist-delete')}
                        a11y={t('wishlist-delete-named', { title: w.title })}
                        onPress={() => {
                          const target = wishes.target(w.id);
                          if (target) {
                            wishes.remove(target);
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
        ))
      )}
    </View>
  );
}
