// Today (#152): the day as one line. A week strip picks the day; the day is
// split into Morning, Afternoon and Evening, each can be folded. Tasks,
// recurring tasks, meals, bills and calendar entries of every space share the
// line. A tap ticks, a toast offers Undo; a long press moves an item to
// another part of the day (and events and meals to another day); a meal's row
// starts cooking mode.

import AsyncStorage from '@react-native-async-storage/async-storage';
import { useEffect, useMemo, useState } from 'react';
import { useTranslation } from 'react-i18next';
import { Pressable, View } from 'react-native';

import { HOUSEHOLD_FOCUS } from '../nav';
import { useHub, type Hub } from '../data/hub';
import { routineOf } from '../features/tasks';
import { formatDay, plusDays, today as todayOf } from '../features/text';
import { weekDays, weekStart } from '../features/meals';
import { PARTS, buildDay, inPart, moveTo, partOfHour, type DayInput, type Part, type Placements, type TimelineItem } from '../features/timeline';
import { rowId, type Space } from '../offline/collection';
import { BottomSheet, EmptyState, SpaceChip, TimelineRow, useToast } from '../ui/design';
import { Button, Icon, Text, colors, radius, size, space, styles } from '../ui/kit';
import { glideNextLayout, useReducedMotion } from '../ui/motion';
import { useDock } from '../ui/dock';
import { SyncNotice } from '../ui/SyncNotice';
import { Cooking } from './Cooking';

const PLACES_KEY = 'timeline-places';
const PART_ICON = { morning: 'morning', afternoon: 'afternoon', evening: 'evening' } as const;

const householdOf = (s: Space): number | null => (s.kind === 'household' ? s.id : null);

/** Everything the day line needs, from every space. */
function dayInput(hub: Hub, day: string, today: string): DayInput {
  const planSpace = new Map(hub.mealPlans.entries().map((e) => [rowId(e.target), e.data.space]));
  const billSpace = new Map(hub.bills.entries().map((e) => [rowId(e.target), e.data.space]));
  return {
    undatedHousehold: HOUSEHOLD_FOCUS,
    tasks: hub.tasks
      .entries()
      .filter((e) => !e.data.repeat)
      .map((e) => ({ row: rowId(e.target), title: e.data.title, due: e.data.due ?? null, done: e.data.done, household: householdOf(e.data.space), waiting: e.waiting })),
    routines: hub.tasks
      .entries()
      .map((e) => routineOf(e, today))
      .filter((r) => r !== null)
      .map((r) => ({ row: r.id, title: r.task.title, due: r.due, lateDays: r.lateDays, household: householdOf(r.task.space), waiting: r.waiting })),
    meals: hub.meals.onDay(day, hub.offline).flatMap((p) => {
      const s = planSpace.get(p.plan);
      return p.rows.map((m) => ({ row: m.id, title: m.title, day: m.day, slot: m.slot, recipe: m.recipe, servings: m.servings, household: s ? householdOf(s) : null, waiting: m.waiting }));
    }),
    bills: hub.bills.rows(null, hub.offline).map((b) => {
      const s = billSpace.get(b.id);
      return { row: b.id, name: b.name, due: b.due, amount: b.amount, household: s ? householdOf(s) : null, waiting: b.waiting };
    }),
    events: hub.calendar
      .entries()
      .filter((e) => e.data.day === day)
      .map((e) => ({ row: rowId(e.target), title: e.data.title, day: e.data.day, household: householdOf(e.data.space), waiting: e.waiting })),
  };
}

export function TodayScreen({ onAdd, onBills, onTasks, onCalendar }: { onAdd?: () => void; onBills?: () => void; onTasks?: () => void; onCalendar?: () => void }) {
  const { t, i18n } = useTranslation();
  const hub = useHub();
  const toast = useToast();
  const reduced = useReducedMotion();
  const today = todayOf();
  const [day, setDay] = useState(today);
  const [places, setPlaces] = useState<Placements>({});
  const [folded, setFolded] = useState<Part[]>([]);
  const [doneNow, setDoneNow] = useState<Set<string>>(new Set());
  const [moving, setMoving] = useState<TimelineItem | null>(null);
  const [cooking, setCooking] = useState<string | null>(null);

  useEffect(() => {
    void AsyncStorage.getItem(PLACES_KEY).then((raw) => {
      if (raw) setPlaces(JSON.parse(raw) as Placements);
    });
  }, []);
  const savePlaces = (next: Placements) => {
    setPlaces(next);
    void AsyncStorage.setItem(PLACES_KEY, JSON.stringify(next));
  };

  // All tasks and the calendar sit with the screen's other actions at the bottom, in thumb reach (#308).
  useDock({
    actions: [
      ...(onTasks ? [{ key: 'tasks', label: t('screen-all-tasks'), icon: 'tasks', onPress: onTasks }] : []),
      ...(onCalendar ? [{ key: 'calendar', label: t('home-section-calendar'), icon: 'calendar', onPress: onCalendar }] : []),
    ],
  });

  const items = buildDay(dayInput(hub, day, today), day, today, places, doneNow);
  const week = useMemo(() => weekDays(weekStart(today)), [today]);
  const busy = new Set(week.filter((d) => buildDay(dayInput(hub, d, today), d, today, {}).some((i) => !i.done)));

  const spaceName = (household: number | null) => hub.households.find((h) => h.id === household)?.name ?? '';
  const markDone = (key: string, on: boolean) =>
    setDoneNow((old) => {
      const next = new Set(old);
      if (on) next.add(key);
      else next.delete(key);
      return next;
    });

  /** Ticks an item at once, then offers to take it back. */
  const tick = (item: TimelineItem) => {
    const target = hub.tasks.target(item.row);
    if (!target) return;
    if (item.kind === 'task') {
      const done = !item.done;
      hub.tasks.setDone(target, done);
      markDone(item.key, done);
      hub.save();
      if (done)
        toast({
          message: t('today-done', { title: item.title }),
          undo: {
            label: t('action-undo'),
            onPress: () => {
              // Taking it back glides the row to its old place, as ticking did (#245).
              glideNextLayout(reduced);
              const again = hub.tasks.target(item.row);
              if (again) hub.tasks.setDone(again, false);
              markDone(item.key, false);
              hub.save();
            },
          },
        });
    } else if (item.kind === 'routine') {
      if (item.done) {
        hub.tasks.uncheck(target);
        markDone(item.key, false);
      } else {
        hub.tasks.check(target, today);
        markDone(item.key, true);
        toast({
          message: t('today-done', { title: item.title }),
          undo: {
            label: t('action-undo'),
            onPress: () => {
              // Taking it back glides the row to its old place, as ticking did (#245).
              glideNextLayout(reduced);
              const again = hub.tasks.target(item.row);
              if (again) hub.tasks.uncheck(again);
              markDone(item.key, false);
              hub.save();
            },
          },
        });
      }
      hub.save();
    }
  };

  /** Moves an item to another part of the day, and an event or a meal to another day. */
  const move = (item: TimelineItem, part: Part, toDay: string) => {
    savePlaces(moveTo(places, item.key, part));
    if (toDay !== item.day) {
      if (item.kind === 'event') {
        const target = hub.calendar.target(item.row);
        const entry = hub.calendar.entries().find((e) => rowId(e.target) === item.row);
        if (target && entry) hub.calendar.edit(target, { title: entry.data.title, color: entry.data.color, day: toDay });
      } else if (item.kind === 'meal' && item.slot && item.recipe && item.servings) {
        const target = hub.meals.target(item.row);
        if (target) hub.meals.edit(target, { day: toDay, slot: item.slot, recipeRow: item.recipe, servings: item.servings });
      }
      hub.save();
    }
    setMoving(null);
    toast({ message: t('today-moved', { title: item.title, part: t(`today-part-${part}`) }) });
  };

  const now = new Date().getHours();
  const currentPart = day === today ? partOfHour(now) : null;
  const recipe = cooking ? hub.recipes.find(cooking) : null;

  const row = (item: TimelineItem) => {
    const chip = item.household !== null ? <SpaceChip compact name={spaceName(item.household)} space={{ kind: 'household', id: item.household }} /> : null;
    const late = item.late ? (item.lateDays > 0 ? t('routine-late', { count: item.lateDays }) : t('tasks-overdue')) : null;
    const meta = item.kind === 'meal' ? t('today-meal-meta', { slot: t(`plan-slot-${item.slot}`), count: item.servings }) : late;
    const kindLabel = t(`today-kind-${item.kind}`);
    return (
      <TimelineRow
        key={item.key}
        kind={item.kind}
        title={item.title}
        meta={item.waiting && hub.offline ? [meta, t('tasks-waiting')].filter(Boolean).join(' · ') : meta}
        late={item.late}
        done={item.done}
        chip={chip}
        time={kindLabel}
        tickLabel={item.kind === 'task' || item.kind === 'routine' ? t(item.done ? 'tasks-reopen' : 'tasks-complete', { title: item.title }) : undefined}
        onTick={item.kind === 'task' || item.kind === 'routine' ? () => tick(item) : undefined}
        action={
          item.kind === 'meal' && item.recipe
            ? { label: t('today-cook'), a11y: t('today-cook-named', { title: item.title }), onPress: () => setCooking(item.recipe!) }
            : item.kind === 'bill' && onBills
              ? { label: t('today-pay'), a11y: t('today-pay-named', { title: item.title }), onPress: onBills }
              : undefined
        }
        onLongPress={() => setMoving(item)}
        onPress={() => setMoving(item)}
      />
    );
  };

  const empty = items.length === 0;

  return (
    <View style={{ gap: space.s4 }}>
      <SyncNotice />
      {/* Seven equal columns instead of a sideways scroll, so a narrow phone shows the whole week (#308). */}
      <View accessibilityLabel={t('today-week')} style={{ flexDirection: 'row', justifyContent: 'space-between', gap: space.s1 }}>
        {week.map((d) => {
          const selected = d === day;
          const date = new Date(`${d}T12:00:00`);
          return (
            <Pressable
              key={d}
              accessibilityRole="button"
              accessibilityState={{ selected }}
              accessibilityLabel={`${formatDay(d, i18n.language)}${busy.has(d) ? `, ${t('today-has-items')}` : ''}`}
              onPress={() => setDay(d)}
              style={{ flex: 1, maxWidth: 56, minHeight: 64, borderRadius: radius.medium, alignItems: 'center', justifyContent: 'center', gap: 2, backgroundColor: selected ? colors.inverse : d === today ? colors.surface : 'transparent', borderWidth: d === today && !selected ? 1.5 : 0, borderColor: colors.control }}
            >
              <Text style={[styles.meta, { color: selected ? colors['on-inverse'] : colors['ink-soft'] }]}>{new Intl.DateTimeFormat(i18n.language, { weekday: 'narrow' }).format(date)}</Text>
              <Text style={{ fontWeight: '700', color: selected ? colors['on-inverse'] : colors.ink }}>{date.getDate()}</Text>
              <View style={{ width: 5, height: 5, borderRadius: 3, backgroundColor: busy.has(d) ? (selected ? colors['on-inverse'] : colors.ink) : 'transparent' }} />
            </Pressable>
          );
        })}
      </View>
      {day !== today ? <Text style={styles.label}>{formatDay(day, i18n.language)}</Text> : null}

      {empty ? (
        <EmptyState icon="today" title={t(day === today ? 'today-empty-title' : 'today-empty-day-title')} note={t('today-empty-note')} action={onAdd ? { label: t('today-empty-action'), onPress: onAdd } : undefined} />
      ) : (
        PARTS.map((part) => {
          const rows = inPart(items, part);
          const isFolded = folded.includes(part);
          const open = rows.filter((r) => !r.done).length;
          return (
            <View key={part} style={{ gap: space.s1 }}>
              <Pressable
                accessibilityRole="button"
                accessibilityState={{ expanded: !isFolded }}
                accessibilityLabel={t('today-part-label', { part: t(`today-part-${part}`), count: open })}
                onPress={() => setFolded(isFolded ? folded.filter((p) => p !== part) : [...folded, part])}
                style={{ flexDirection: 'row', alignItems: 'center', gap: space.s2, minHeight: size.touch }}
              >
                <Icon name={PART_ICON[part]} color={currentPart === part ? colors.ink : colors['ink-soft']} />
                <Text accessibilityRole="header" style={[styles.subheading, { flex: 1, color: currentPart === part ? colors.ink : colors['ink-soft'] }]}>
                  {t(`today-part-${part}`)}
                </Text>
                {rows.length > 0 ? <Text style={styles.meta}>{t('today-open', { count: open })}</Text> : null}
                <Icon name={isFolded ? 'chevron' : 'chevron-down'} size={18} color={colors['ink-soft']} />
              </Pressable>
              {!isFolded ? (
                rows.length === 0 ? (
                  <Text style={[styles.note, { paddingLeft: size.touch + space.s3 }]}>{t('today-part-empty')}</Text>
                ) : (
                  <View style={[styles.card, { paddingVertical: space.s1, paddingHorizontal: space.s2 }]}>{rows.map(row)}</View>
                )
              ) : null}
            </View>
          );
        })
      )}

      <BottomSheet visible={moving !== null} title={moving ? t('today-move-title', { title: moving.title }) : ''} closeLabel={t('action-close')} onClose={() => setMoving(null)}>
        {moving ? (
          <>
            <Text style={styles.label}>{t('today-move-part')}</Text>
            <View style={styles.row}>
              {PARTS.map((p) => (
                <Button key={p} primary={p === moving.part} outline={p !== moving.part} label={t(`today-part-${p}`)} onPress={() => move(moving, p, moving.day)} />
              ))}
            </View>
            {moving.kind === 'event' || moving.kind === 'meal' ? (
              <>
                <Text style={styles.label}>{t('today-move-day')}</Text>
                <View style={styles.row}>
                  {[0, 1, 2, 3, 4, 5, 6].map((n) => {
                    const d = plusDays(moving.day, n);
                    return <Button key={d} small primary={n === 0} outline={n !== 0} label={n === 0 ? t('today-same-day') : formatDay(d, i18n.language)} onPress={() => move(moving, moving.part, d)} />;
                  })}
                </View>
              </>
            ) : (
              <Text style={styles.note}>{t('today-move-note')}</Text>
            )}
          </>
        ) : null}
      </BottomSheet>

      {recipe ? <Cooking recipe={recipe} onClose={() => setCooking(null)} /> : null}
    </View>
  );
}
