import { randomUUID } from 'expo-crypto';
import { useState } from 'react';
import { useTranslation } from 'react-i18next';
import { View } from 'react-native';

import { useHub, type Hub } from '../data/hub';
import { formatDay, today } from '../features/text';
import type { Refusal, TaskRow } from '../features/tasks';
import type { Space } from '../offline/collection';
import { Button, Choice, Field, Text, space as gap, styles } from '../ui/kit';
import { useDock } from '../ui/dock';
import { CheckRow, Dialog, EmptyCard, RowsCard } from '../ui/parts';
import { SyncNotice } from '../ui/SyncNotice';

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

/** One task as a row that ticks it off. */
export function TaskItem({ row, showSpace }: { row: TaskRow; showSpace?: boolean }) {
  const { t } = useTranslation();
  const hub = useHub();
  const task = row.task;
  const nameOf = (id: number) => hub.households.flatMap((h) => h.members ?? []).find((m) => m.id === id)?.name;
  const spaceName =
    task.space.kind === 'personal'
      ? t('space-personal')
      : (hub.households.find((h) => h.id === (task.space as { id: number }).id)?.name ?? '');
  const details = [
    ...(showSpace ? [spaceName] : []),
    ...(task.due ? [`${row.overdue ? `${t('tasks-overdue')} · ` : ''}${t('tasks-due', { date: formatDay(task.due, hub.formatLocale) })}`] : []),
    ...(task.assignee ? [t('tasks-for', { name: nameOf(task.assignee) ?? t('tasks-someone') })] : []),
    ...(row.waiting && hub.offline ? [t('tasks-waiting')] : []),
  ];
  return (
    <View style={{ gap: gap.s1 }}>
      <CheckRow
        checked={task.done}
        label={t(task.done ? 'tasks-reopen' : 'tasks-complete', { title: task.title })}
        title={task.title}
        meta={details.join(' · ')}
        late={row.overdue}
        onPress={() => {
          const target = hub.tasks.target(row.id);
          if (target) {
            hub.tasks.setDone(target, !task.done);
            hub.save();
          }
        }}
      />
      {task.note ? <Text style={styles.note}>{task.note}</Text> : null}
    </View>
  );
}

export function TasksScreen({ space }: { space: Space }) {
  const { t } = useTranslation();
  const hub = useHub();
  const day = today();
  const [adding, setAdding] = useState(false);
  const [title, setTitle] = useState('');
  const [note, setNote] = useState('');
  const [due, setDue] = useState('');
  const [assignee, setAssignee] = useState<number | null>(null);
  const [error, setError] = useState<string | null>(null);
  useDock({ onAdd: () => setAdding(true), addLabel: t('tasks-add') });

  const people = members(hub, space);
  const rows = hub.tasks.rows(space, day);

  const close = () => {
    setAdding(false);
    setError(null);
  };

  const add = () => {
    const refusal = hub.tasks.add(space, { title, note, due, assignee }, randomUUID(), people.map((m) => m.id));
    if (refusal) return setError(t(refusalKeys[refusal] ?? 'error-task-title'));
    close();
    setTitle('');
    setNote('');
    setDue('');
    setAssignee(null);
    hub.save();
  };

  const optional = (key: string) => t('profile-optional', { label: t(key) });

  return (
    <View style={{ gap: gap.s4 }}>
      <SyncNotice />
      <Dialog visible={adding} title={t('tasks-add-heading')} error={error} onClose={close}>
        <Field label={t('tasks-field-title')} value={title} onChangeText={setTitle} />
        <Field label={optional('tasks-field-note')} value={note} onChangeText={setNote} />
        <Field label={optional('tasks-field-due')} hint={t('tasks-due-hint')} value={due} autoCapitalize="none" onChangeText={setDue} />
        {people.length > 0 ? (
          <Choice
            label={optional('tasks-field-assignee')}
            value={assignee ?? 0}
            options={[{ value: 0, label: t('tasks-assignee-nobody') }, ...people.map((m) => ({ value: m.id, label: m.name }))]}
            onChange={(v) => setAssignee(v === 0 ? null : v)}
          />
        ) : null}
        <View style={styles.row}>
          <Button primary label={t('tasks-add')} onPress={add} />
          <Button outline label={t('tasks-cancel')} onPress={close} />
        </View>
      </Dialog>

      {rows.length === 0 ? (
        <EmptyCard icon="tasks" title={t('tasks-empty-home-title')} note={t('tasks-empty-home-note')} />
      ) : (
        <RowsCard>
          {rows.map((r) => (
            <TaskItem key={r.id} row={r} />
          ))}
        </RowsCard>
      )}
    </View>
  );
}
