import { addMonths, format, parse } from 'date-fns';
import { randomUUID } from 'expo-crypto';
import { useState } from 'react';
import { useTranslation } from 'react-i18next';
import { Pressable, View } from 'react-native';

import { useHub } from '../data/hub';
import { entryColors, type EntryRow, type Refusal } from '../features/calendar';
import { plusDays, today as todayDay } from '../features/text';
import { personal, sameSpace, type Space } from '../offline/collection';
import { WEEKDAYS } from '../region';
import { Button, Choice, Empty, ErrorText, Field, Heading, Text, colors, styles } from '../ui/kit';
import { SyncNotice } from '../ui/SyncNotice';

const DAY = 'yyyy-MM-dd';

/** Marker colours, with the colour's name on screen readers so colour is not the only sign. */
const swatch: Record<string, string> = {
  recipes: '#c62828',
  cooking: '#b26a00',
  money: '#2e7d32',
  home: '#6a1b9a',
};

const refusalKeys: Record<Refusal, string> = {
  title: 'error-entry-title',
  color: 'error-entry-color',
  day: 'error-entry-day',
};

interface Draft {
  row: string | null;
  title: string;
  color: string;
  day: string;
  space: Space;
}

export function CalendarScreen() {
  const { t, i18n } = useTranslation();
  const hub = useHub();
  const calendar = hub.calendar;
  const today = todayDay();
  const [first, setFirst] = useState(() => today.slice(0, 8) + '01');
  const [selected, setSelected] = useState<string | null>(null);
  const [draft, setDraft] = useState<Draft | null>(null);
  const [error, setError] = useState<string | null>(null);

  const long = (day: string) =>
    new Intl.DateTimeFormat(hub.formatLocale, { dateStyle: 'long' }).format(parse(day, DAY, new Date(0)));
  const monthTitle = new Intl.DateTimeFormat(hub.formatLocale, { month: 'long', year: 'numeric' }).format(
    parse(first, DAY, new Date(0)),
  );
  const weekStart = Math.max(0, WEEKDAYS.indexOf(hub.profile.first_weekday as (typeof WEEKDAYS)[number]));
  const weekdays = Array.from({ length: 7 }, (_, i) =>
    new Intl.DateTimeFormat(hub.formatLocale, { weekday: 'short' }).format(new Date(2026, 0, 5 + ((i + weekStart) % 7))),
  );
  const cells = calendar.month(first, today, weekStart);
  const spaces: { space: Space; label: string }[] = [
    { space: personal, label: t('space-personal') },
    ...hub.households.map((h) => ({ space: { kind: 'household', id: h.id } as Space, label: h.name })),
  ];
  const spaceIndex = (s: Space) => spaces.findIndex((x) => sameSpace(x.space, s));

  const ownerName = (e: EntryRow) =>
    e.entry.owner === hub.user.id || e.entry.owner === 0
      ? hub.user.name
      : (hub.households.flatMap((h) => h.members ?? []).find((m) => m.id === e.entry.owner)?.name ?? t('tasks-someone'));

  const save = () => {
    if (!draft) return;
    const fields = { title: draft.title, color: draft.color, day: draft.day };
    let refusal: Refusal | null = null;
    if (draft.row === null) refusal = calendar.add(draft.space, fields, randomUUID());
    else {
      const target = calendar.target(draft.row);
      if (target) refusal = calendar.edit(target, fields);
    }
    if (refusal) return setError(t(refusalKeys[refusal]));
    setError(null);
    setDraft(null);
    hub.save();
  };

  const entry = (e: EntryRow) => (
    <View key={e.id} style={[styles.card, { marginVertical: 4 }]}>
      <Text style={styles.name}>
        <Text style={{ color: swatch[e.entry.color] }}>● </Text>
        {e.entry.title}
      </Text>
      <Text style={styles.muted}>
        {t(`calendar-color-${e.entry.color}`)} · {t('calendar-by', { name: ownerName(e) })}
      </Text>
      {e.waiting && hub.offline ? <Text style={styles.muted}>{t('tasks-waiting')}</Text> : null}
      <View style={styles.row}>
        <Button
          label={t('calendar-edit')}
          a11y={t('calendar-edit-label', { title: e.entry.title })}
          onPress={() =>
            setDraft({ row: e.id, title: e.entry.title, color: e.entry.color, day: e.entry.day, space: e.entry.space })
          }
        />
        <Button
          label={t('calendar-delete')}
          a11y={t('calendar-delete-label', { title: e.entry.title })}
          onPress={() => {
            const target = calendar.target(e.id);
            if (target) {
              calendar.remove(target);
              hub.save();
            }
          }}
        />
      </View>
    </View>
  );

  const list = (day: string, emptyKey: string) => {
    const rows = calendar.on(day, true);
    return rows.length === 0 ? <Text style={styles.muted}>{t(emptyKey)}</Text> : rows.map(entry);
  };

  if (draft) {
    return (
      <View style={{ gap: 12 }}>
        <Heading>{t('calendar-heading')}</Heading>
        <Heading small>{draft.row === null ? t('calendar-add-heading') : t('calendar-edit-heading')}</Heading>
        <Field label={t('calendar-field-title')} value={draft.title} onChangeText={(title) => setDraft({ ...draft, title })} />
        <Choice
          label={t('calendar-field-color')}
          value={draft.color}
          options={entryColors.map((c) => ({ value: c as string, label: t(`calendar-color-${c}`) }))}
          onChange={(color) => setDraft({ ...draft, color })}
        />
        <Field
          label={t('calendar-field-day')}
          hint={t('tasks-due-hint')}
          autoCapitalize="none"
          value={draft.day}
          onChangeText={(day) => setDraft({ ...draft, day })}
        />
        {draft.row === null ? (
          <Choice
            label={t('calendar-field-space')}
            value={Math.max(0, spaceIndex(draft.space))}
            options={spaces.map((s, i) => ({ value: i, label: s.label }))}
            onChange={(i) => setDraft({ ...draft, space: spaces[i].space })}
          />
        ) : (
          <Text style={styles.muted}>{t('calendar-space-fixed')}</Text>
        )}
        {error ? <ErrorText>{error}</ErrorText> : null}
        <View style={styles.row}>
          <Button primary label={t(draft.row === null ? 'calendar-add' : 'calendar-save')} onPress={save} />
          <Button
            label={t('calendar-cancel')}
            onPress={() => {
              setDraft(null);
              setError(null);
            }}
          />
        </View>
      </View>
    );
  }

  return (
    <View style={{ gap: 12 }}>
      <Heading>{t('calendar-heading')}</Heading>
      <SyncNotice />
      <View style={styles.row}>
        <Button
          label="‹"
          a11y={t('calendar-previous')}
          onPress={() => setFirst(format(addMonths(parse(first, DAY, new Date(0)), -1), DAY))}
        />
        <Text accessibilityRole="header" style={[styles.name, styles.grow, { textAlign: 'center' }]}>
          {monthTitle}
        </Text>
        <Button
          label="›"
          a11y={t('calendar-next')}
          onPress={() => setFirst(format(addMonths(parse(first, DAY, new Date(0)), 1), DAY))}
        />
      </View>
      <View style={styles.row}>
        <Button label={t('calendar-go-today')} onPress={() => { setFirst(today.slice(0, 8) + '01'); setSelected(today); }} />
        <Button
          primary
          label={t('calendar-add')}
          onPress={() => setDraft({ row: null, title: '', color: 'home', day: selected ?? today, space: personal })}
        />
      </View>
      <View style={{ flexDirection: 'row' }}>
        {weekdays.map((d) => (
          <Text key={d} style={[styles.grow, { textAlign: 'center' }, styles.muted]}>
            {d}
          </Text>
        ))}
      </View>
      <View style={{ flexDirection: 'row', flexWrap: 'wrap' }}>
        {cells.map((c) => (
          <Pressable
            key={c.day}
            accessibilityRole="button"
            accessibilityState={{ selected: c.day === selected }}
            accessibilityLabel={t('calendar-day-label', { date: long(c.day), count: c.count })}
            onPress={() => setSelected(c.day)}
            style={{
              width: `${100 / 7}%`,
              minHeight: 48,
              alignItems: 'center',
              padding: 2,
              borderWidth: c.day === selected ? 2 : c.today ? 1 : 0,
              borderColor: colors.primary,
              borderRadius: 6,
            }}
          >
            <Text style={{ color: c.inMonth ? colors.text : colors.muted, fontWeight: c.today ? '700' : '400' }}>
              {c.number}
            </Text>
            <Text>
              {c.markers.map((m, i) => (
                <Text key={i} style={{ color: swatch[m] }}>
                  ●
                </Text>
              ))}
              {c.more > 0 ? `+${c.more}` : ''}
            </Text>
          </Pressable>
        ))}
      </View>

      {selected ? (
        <>
          <Heading small>{long(selected)}</Heading>
          {list(selected, 'calendar-empty-day')}
        </>
      ) : (
        <Text style={styles.muted}>{t('calendar-pick-day')}</Text>
      )}
      <Heading small>{t('calendar-today')}</Heading>
      {list(today, 'calendar-empty-today')}
      <Heading small>{t('calendar-tomorrow')}</Heading>
      {list(plusDays(today, 1), 'calendar-empty-tomorrow')}
      {cells.length === 0 ? <Empty title={t('calendar-pick-day')} /> : null}
    </View>
  );
}
