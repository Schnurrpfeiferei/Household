import { randomUUID } from 'expo-crypto';
import { useState } from 'react';
import { useTranslation } from 'react-i18next';
import { Alert, View } from 'react-native';

import { useHub } from '../data/hub';
import { formatDay, today as todayDay } from '../features/text';
import { repeatKinds, type RepeatKind, type Routine } from '../features/tasks';
import type { Space } from '../offline/collection';
import { Button, Choice, Empty, ErrorText, Field, Heading, Text, colors, styles } from '../ui/kit';
import { SyncNotice } from '../ui/SyncNotice';

/** One recurring task: when it is due, and what can be done to it. */
export function RoutineCard({
  routine,
  today,
  showSpace,
  onEdit,
}: {
  routine: Routine;
  today: string;
  showSpace?: boolean;
  onEdit?: () => void;
}) {
  const { t, i18n } = useTranslation();
  const hub = useHub();
  const { task } = routine;
  const { repeat } = task;
  const status =
    routine.lateDays > 0
      ? t('routine-late', { count: routine.lateDays })
      : routine.dueNow
        ? t('routine-due-today')
        : t('routine-in', { count: Math.max(1, daysUntil(routine.due, today)) });
  const spaceName =
    task.space.kind === 'personal'
      ? t('space-personal')
      : (hub.households.find((h) => h.id === (task.space as { id: number }).id)?.name ?? '');
  const target = () => hub.tasks.target(routine.id);

  const confirmDelete = () =>
    Alert.alert(t('routine-delete-title', { title: task.title }), t('routine-delete-note'), [
      { text: t('routine-cancel'), style: 'cancel' },
      {
        text: t('routine-delete-button'),
        style: 'destructive',
        onPress: () => {
          const tg = target();
          if (tg) {
            hub.tasks.remove(tg);
            hub.save();
          }
        },
      },
    ]);

  return (
    <View style={[styles.card, { marginVertical: 4 }]}>
      <Text style={styles.name}>{task.title}</Text>
      <Text>
        {t(`routine-kind-${repeat.kind}`)} · {t('routine-every', { count: repeat.every_days })}
      </Text>
      <Text style={routine.lateDays > 0 ? { color: colors.error } : undefined}>{status}</Text>
      <Text style={styles.muted}>
        {repeat.checked ? t('routine-checked', { date: formatDay(repeat.checked, hub.formatLocale) }) : t('routine-never')}
      </Text>
      {task.note ? <Text style={styles.muted}>{task.note}</Text> : null}
      {showSpace ? <Text style={styles.muted}>{spaceName}</Text> : null}
      {routine.waiting && hub.offline ? <Text style={styles.muted}>{t('tasks-waiting')}</Text> : null}
      <View style={styles.row}>
        <Button
          primary
          label="✓"
          a11y={t('routine-check', { title: task.title })}
          onPress={() => {
            const tg = target();
            if (tg) {
              hub.tasks.check(tg, todayDay());
              hub.save();
            }
          }}
        />
        {repeat.checked ? (
          <Button
            label="↶"
            a11y={t('routine-undo', { title: task.title })}
            onPress={() => {
              const tg = target();
              if (tg) {
                hub.tasks.uncheck(tg);
                hub.save();
              }
            }}
          />
        ) : null}
        {onEdit ? (
          <>
            <Button
              label="✎"
              a11y={t('routine-edit', { title: task.title })}
              onPress={onEdit}
            />
            <Button
              label="✕"
              a11y={t('routine-delete', { title: task.title })}
              onPress={confirmDelete}
            />
          </>
        ) : null}
      </View>
    </View>
  );
}

const daysUntil = (due: string | null, today: string): number => {
  if (!due) return 0;
  const [y1, m1, d1] = today.split('-').map(Number);
  const [y2, m2, d2] = due.split('-').map(Number);
  return Math.round((Date.UTC(y2, m2 - 1, d2) - Date.UTC(y1, m1 - 1, d1)) / 86_400_000);
};

interface Draft {
  row: string | null;
  title: string;
  note: string;
  kind: RepeatKind;
  every: string;
}

const blank: Draft = { row: null, title: '', note: '', kind: 'chore', every: '7' };

export function RoutinesScreen({ space }: { space: Space }) {
  const { t } = useTranslation();
  const hub = useHub();
  const tasks = hub.tasks;
  const day = todayDay();
  const [draft, setDraft] = useState<Draft | null>(null);
  const [error, setError] = useState<string | null>(null);
  // Redraw when the filter changes: it is part of the collection, not of a hook.
  const [filter, setFilter] = useState<RepeatKind | null>(tasks.filter);
  tasks.filter = filter;

  const routines = tasks.routines(space, day);
  const todo = routines.filter((r) => r.dueNow);
  const later = routines.filter((r) => !r.dueNow);

  const save = () => {
    if (!draft) return;
    const every = /^\d+$/.test(draft.every.trim()) ? Number(draft.every) : 0;
    const repeat = { kind: draft.kind, every_days: every };
    let refusal: string | null;
    if (draft.row === null) refusal = tasks.add(space, { title: draft.title, note: draft.note, repeat }, randomUUID(), []);
    else {
      const target = tasks.target(draft.row);
      refusal = target ? tasks.update(target, draft.title, draft.note, repeat) : null;
    }
    if (refusal) return setError(t(refusal === 'interval' ? 'error-task-interval' : refusal === 'note' ? 'error-task-note' : 'error-task-title'));
    setError(null);
    setDraft(null);
    hub.save();
  };

  return (
    <View style={{ gap: 12 }}>
      <Heading>{t('home-section-routines')}</Heading>
      <SyncNotice />
      {draft ? (
        <View style={{ gap: 12 }}>
          <Heading small>{draft.row === null ? t('routine-add-heading') : t('routine-edit-heading')}</Heading>
          <Field label={t('tasks-field-title')} value={draft.title} onChangeText={(title) => setDraft({ ...draft, title })} />
          <Field label={t('tasks-field-note')} value={draft.note} multiline onChangeText={(note) => setDraft({ ...draft, note })} />
          <Choice
            label={t('routine-field-kind')}
            value={draft.kind}
            options={repeatKinds.map((k) => ({ value: k, label: t(`routine-kind-${k}`) }))}
            onChange={(kind) => setDraft({ ...draft, kind })}
          />
          <Field
            label={t('routine-field-every')}
            hint={t('routine-every-hint')}
            keyboardType="number-pad"
            value={draft.every}
            onChangeText={(every) => setDraft({ ...draft, every })}
          />
          {error ? <ErrorText>{error}</ErrorText> : null}
          <View style={styles.row}>
            <Button primary label={t('routine-save')} onPress={save} />
            <Button
              label={t('routine-cancel')}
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
            <Button primary label={t('routine-add')} onPress={() => setDraft(blank)} />
          </View>
          <Choice
            value={filter ?? 'all'}
            options={[
              { value: 'all', label: t('routine-filter-all') },
              ...repeatKinds.map((k) => ({ value: k as string, label: t(`routine-filter-${k}`) })),
            ]}
            onChange={(v) => setFilter(v === 'all' ? null : (v as RepeatKind))}
          />
          <Heading small>{t('routine-section-todo')}</Heading>
          {todo.length === 0 ? (
            <Empty title={t('routine-empty-todo-title')} note={t('routine-empty-todo-note')} />
          ) : (
            todo.map((r) => (
              <RoutineCard
                key={r.id}
                routine={r}
                today={day}
                onEdit={() =>
                  setDraft({
                    row: r.id,
                    title: r.task.title,
                    note: r.task.note ?? '',
                    kind: r.task.repeat.kind,
                    every: String(r.task.repeat.every_days),
                  })
                }
              />
            ))
          )}
          <Heading small>{t('routine-section-later')}</Heading>
          {later.length === 0 ? (
            <Empty title={t('routine-empty-later-title')} note={t('routine-empty-later-note')} />
          ) : (
            later.map((r) => (
              <RoutineCard
                key={r.id}
                routine={r}
                today={day}
                onEdit={() =>
                  setDraft({
                    row: r.id,
                    title: r.task.title,
                    note: r.task.note ?? '',
                    kind: r.task.repeat.kind,
                    every: String(r.task.repeat.every_days),
                  })
                }
              />
            ))
          )}
        </>
      )}
    </View>
  );
}
