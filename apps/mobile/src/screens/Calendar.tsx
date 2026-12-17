import { addMonths, format, parse } from 'date-fns';
import { randomUUID } from 'expo-crypto';
import { useState } from 'react';
import { useTranslation } from 'react-i18next';
import { Pressable, View } from 'react-native';

import { useHub } from '../data/hub';
import { entryColors, type EntryRow, type Refusal } from '../features/calendar';
import { today as todayDay } from '../features/text';
import { personal, sameSpace, type Space } from '../offline/collection';
import { WEEKDAYS } from '../region';
import { Button, Card, Choice, Field, Icon, Text, colors, radius, size, space as gap, styles } from '../ui/kit';
import { useDock } from '../ui/dock';
import { Dialog } from '../ui/parts';
import { SyncNotice } from '../ui/SyncNotice';

const DAY = 'yyyy-MM-dd';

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

/** The colour of a calendar colour, which is named after an area. */
const dot = (name: string): string => colors[name as 'recipes'] ?? colors.ink;

export function CalendarScreen() {
  const { t } = useTranslation();
  const hub = useHub();
  const calendar = hub.calendar;
  const today = todayDay();
  const [first, setFirst] = useState(() => today.slice(0, 8) + '01');
  const [selected, setSelected] = useState<string | null>(today);
  const [draft, setDraft] = useState<Draft | null>(null);
  const [error, setError] = useState<string | null>(null);
  useDock({
    onAdd: () => setDraft({ row: null, title: '', color: 'home', day: selected ?? today, space: personal }),
    addLabel: t('calendar-add'),
  });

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

  const close = () => {
    setDraft(null);
    setError(null);
  };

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
    close();
    hub.save();
  };

  const entry = (e: EntryRow) => (
    <View key={e.id} style={{ flexDirection: 'row', flexWrap: 'wrap', alignItems: 'center', gap: gap.s2 }}>
      <View style={{ width: 12, height: 12, borderRadius: 6, backgroundColor: dot(e.entry.color) }} />
      <Text style={{ flex: 1, minWidth: 128 }}>
        {e.entry.title}
        <Text style={styles.meta}>
          {' '}
          · {t(`calendar-color-${e.entry.color}`)} · {t('calendar-by', { name: ownerName(e) })}
          {e.waiting && hub.offline ? ` · ${t('tasks-waiting')}` : ''}
        </Text>
      </Text>
      <Button
        small
        label={t('calendar-edit')}
        a11y={t('calendar-edit-label', { title: e.entry.title })}
        onPress={() => setDraft({ row: e.id, title: e.entry.title, color: e.entry.color, day: e.entry.day, space: e.entry.space })}
      />
      <Button
        small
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
  );

  const move = (by: number) => setFirst(format(addMonths(parse(first, DAY, new Date(0)), by), DAY));
  const dayRows = selected ? calendar.on(selected, true) : [];

  return (
    <View style={{ gap: gap.s4 }}>
      <SyncNotice />
      <Dialog
        visible={draft !== null}
        title={draft?.row === null ? t('calendar-add-heading') : t('calendar-edit-heading')}
        error={error}
        onClose={close}
        footer={<Button primary label={t(draft?.row == null ? 'calendar-add' : 'calendar-save')} onPress={save} />}
      >
        {draft ? (
          <>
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
            ) : null}
            <Text style={styles.meta}>{t('calendar-space-fixed')}</Text>
          </>
        ) : null}
      </Dialog>

      <Card>
        {/* The month on one line between its arrows; Today as a link under it when another month is shown (#222). */}
        <View style={{ flexDirection: 'row', alignItems: 'center', gap: gap.s1 }}>
          <Pressable accessibilityRole="button" accessibilityLabel={t('calendar-previous')} onPress={() => move(-1)} style={({ pressed }) => ({ width: size.touch, height: size.touch, borderRadius: radius.pill, alignItems: 'center', justifyContent: 'center', backgroundColor: pressed ? colors.sunken : 'transparent' })}>
            <Icon name="back" size={22} />
          </Pressable>
          <View style={{ flex: 1, alignItems: 'center', gap: 2 }}>
            <Text accessibilityRole="header" numberOfLines={1} style={[styles.subheading, { textAlign: 'center' }]}>
              {monthTitle}
            </Text>
            {first !== today.slice(0, 8) + '01' ? (
              <Pressable
                accessibilityRole="button"
                hitSlop={10}
                onPress={() => {
                  setFirst(today.slice(0, 8) + '01');
                  setSelected(today);
                }}
              >
                <Text style={[styles.meta, { color: colors.ink, textDecorationLine: 'underline' }]}>{t('calendar-go-today')}</Text>
              </Pressable>
            ) : null}
          </View>
          <Pressable accessibilityRole="button" accessibilityLabel={t('calendar-next')} onPress={() => move(1)} style={({ pressed }) => ({ width: size.touch, height: size.touch, borderRadius: radius.pill, alignItems: 'center', justifyContent: 'center', backgroundColor: pressed ? colors.sunken : 'transparent' })}>
            <Icon name="chevron" size={22} />
          </Pressable>
        </View>
        <View style={{ flexDirection: 'row' }}>
          {weekdays.map((d) => (
            <Text key={d} style={[styles.label, { flex: 1, textAlign: 'center', color: colors['ink-soft'] }]}>
              {d}
            </Text>
          ))}
        </View>
        <View style={{ flexDirection: 'row', flexWrap: 'wrap' }}>
          {cells.map((c) => {
            const chosen = c.day === selected;
            return (
              <View key={c.day} style={{ width: `${100 / 7}%`, padding: 2 }}>
                <Pressable
                  accessibilityRole="button"
                  accessibilityState={{ selected: chosen }}
                  accessibilityLabel={t('calendar-day-label', { date: long(c.day), count: c.count })}
                  onPress={() => setSelected(c.day)}
                  // The chosen day is filled and today outlined, as in Today's week strip (#308).
                  style={{
                    minHeight: size.control,
                    alignItems: 'center',
                    gap: gap.s1,
                    padding: gap.s1,
                    borderWidth: 1.5,
                    borderColor: !chosen && c.today ? colors.control : 'transparent',
                    borderRadius: radius.medium,
                    backgroundColor: chosen ? colors.inverse : 'transparent',
                  }}
                >
                  <Text
                    style={{
                      color: chosen ? colors['on-inverse'] : c.inMonth ? colors.ink : colors['ink-soft'],
                      fontWeight: c.today || chosen ? '700' : '400',
                    }}
                  >
                    {c.number}
                  </Text>
                  <View style={{ flexDirection: 'row', gap: 2, minHeight: 8, alignItems: 'center' }}>
                    {c.markers.map((m, i) => (
                      <View key={i} style={{ width: 8, height: 8, borderRadius: 4, backgroundColor: dot(m), borderWidth: chosen ? 1 : 0, borderColor: colors['on-inverse'] }} />
                    ))}
                    {c.more > 0 ? <Text style={{ fontSize: 11, lineHeight: 12, color: chosen ? colors['on-inverse'] : colors.ink }}>+{c.more}</Text> : null}
                  </View>
                </Pressable>
              </View>
            );
          })}
        </View>
        {selected ? (
          <View style={{ gap: gap.s2 }} accessibilityLiveRegion="polite">
            <Text style={styles.label}>{long(selected)}</Text>
            {dayRows.length === 0 ? <Text style={styles.note}>{t('calendar-empty-day')}</Text> : dayRows.map(entry)}
          </View>
        ) : (
          <Text style={styles.note}>{t('calendar-pick-day')}</Text>
        )}
      </Card>
    </View>
  );
}
