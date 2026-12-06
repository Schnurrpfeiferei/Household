import { randomUUID } from 'expo-crypto';
import { useState } from 'react';
import { useTranslation } from 'react-i18next';
import { Pressable, View } from 'react-native';

import { useHub, type Hub } from '../data/hub';
import { formatDay, today } from '../features/text';
import type { Refusal, TaskRow } from '../features/tasks';
import type { Space } from '../offline/collection';
import { Button, Choice, Empty, ErrorText, Field, Heading, Text, colors, styles } from '../ui/kit';
import { SyncNotice } from '../ui/SyncNotice';
import { RoutineCard } from './Routines';

const refusalKeys: Partial<Record<Refusal, string>> = {
  title: 'error-task-title',
  note: 'error-task-note',
  due: 'error-task-due',
  assignee: 'error-task-assignee',
  interval: 'error-task-interval',
};

/** Who may be given a task in `space`: the household's members. */
function members(hub: Hub, space: Space) {
  if (space.kind !== 'household') return [];
  return hub.households.find((h) => h.id === space.id)?.members ?? [];
}

export function TasksScreen({ space }: { space: Space }) {
  const { t, i18n } = useTranslation();
  const hub = useHub();
  const day = today();
  const [adding, setAdding] = useState(false);
  const [title, setTitle] = useState('');
  const [note, setNote] = useState('');
  const [due, setDue] = useState('');
  const [assignee, setAssignee] = useState<number | null>(null);
  const [error, setError] = useState<string | null>(null);

  const people = members(hub, space);
  const nameOf = (id: number) => hub.households.flatMap((h) => h.members ?? []).find((m) => m.id === id)?.name;
  const rows = hub.tasks.rows(space, day);
  const dueNow = hub.tasks.dueToday(day);
  const routinesNow = hub.tasks.routines(null, day);

  const add = () => {
    const refusal = hub.tasks.add(
      space,
      { title, note, due, assignee },
      randomUUID(),
      people.map((m) => m.id),
    );
    if (refusal) return setError(t(refusalKeys[refusal] ?? 'error-task-title'));
    setError(null);
    setAdding(false);
    setTitle('');
    setNote('');
    setDue('');
    setAssignee(null);
    hub.save();
  };

  const row = (r: TaskRow) => {
    const task = r.task;
    const space = task.space.kind === 'personal' ? t('space-personal') : (hub.households.find((h) => h.id === (task.space as { id: number }).id)?.name ?? '');
    return (
      <Pressable
        key={r.id}
        accessibilityRole="checkbox"
        accessibilityState={{ checked: task.done }}
        accessibilityLabel={t(task.done ? 'tasks-reopen' : 'tasks-complete', { title: task.title })}
        onPress={() => {
          const target = hub.tasks.target(r.id);
          if (target) {
            hub.tasks.setDone(target, !task.done);
            hub.save();
          }
        }}
        style={[styles.card, { marginVertical: 4 }]}
      >
        <Text style={[styles.name, task.done && { textDecorationLine: 'line-through' }]}>
          {task.done ? '☑ ' : '☐ '}
          {task.title}
        </Text>
        {task.note ? <Text style={styles.muted}>{task.note}</Text> : null}
        {task.due ? (
          <Text style={r.overdue ? { color: colors.error } : styles.muted}>
            {r.overdue ? `${t('tasks-overdue')} · ` : ''}
            {t('tasks-due', { date: formatDay(task.due, hub.formatLocale) })}
          </Text>
        ) : null}
        {task.assignee ? (
          <Text style={styles.muted}>{t('tasks-for', { name: nameOf(task.assignee) ?? t('tasks-someone') })}</Text>
        ) : null}
        <Text style={styles.muted}>{space}</Text>
        {r.waiting && hub.offline ? <Text style={styles.muted}>{t('tasks-waiting')}</Text> : null}
      </Pressable>
    );
  };

  return (
    <View style={{ gap: 12 }}>
      <Heading>{t('home-section-tasks')}</Heading>
      <SyncNotice />

      <Heading small>{t('calendar-today')}</Heading>
      {dueNow.length + routinesNow.length === 0 ? (
        <Empty title={t('tasks-empty-today-title')} note={t('tasks-empty-today-note')} />
      ) : (
        <>
          {dueNow.map(row)}
          {routinesNow.map((r) => (
            <RoutineCard key={r.id} routine={r} today={day} showSpace />
          ))}
        </>
      )}

      {adding ? (
        <View style={{ gap: 12 }}>
          <Heading small>{t('tasks-add-heading')}</Heading>
          <Field label={t('tasks-field-title')} value={title} onChangeText={setTitle} />
          <Field label={t('tasks-field-note')} value={note} multiline onChangeText={setNote} />
          <Field label={t('tasks-field-due')} hint={t('tasks-due-hint')} value={due} autoCapitalize="none" onChangeText={setDue} />
          {people.length > 0 ? (
            <Choice
              label={t('tasks-field-assignee')}
              value={assignee ?? 0}
              options={[{ value: 0, label: t('tasks-assignee-nobody') }, ...people.map((m) => ({ value: m.id, label: m.name }))]}
              onChange={(v) => setAssignee(v === 0 ? null : v)}
            />
          ) : null}
          {error ? <ErrorText>{error}</ErrorText> : null}
          <View style={styles.row}>
            <Button primary label={t('tasks-add')} onPress={add} />
            <Button
              label={t('tasks-cancel')}
              onPress={() => {
                setAdding(false);
                setError(null);
              }}
            />
          </View>
        </View>
      ) : (
        <View style={styles.row}>
          <Button primary label={t('tasks-add')} onPress={() => setAdding(true)} />
        </View>
      )}

      {rows.length === 0 ? <Empty title={t('tasks-empty-home-title')} note={t('tasks-empty-home-note')} /> : rows.map(row)}
    </View>
  );
}
