import { randomUUID } from 'expo-crypto';
import { useMemo, useState } from 'react';
import { useTranslation } from 'react-i18next';
import { View } from 'react-native';

import { useHub } from '../data/hub';
import { formatDay, today as todayDay } from '../features/text';
import { repeatKinds, type RepeatKind, type Routine } from '../features/tasks';
import type { Space } from '../offline/collection';
import { Button, Choice, Field, Text, colors, space, styles } from '../ui/kit';
import { useDock } from '../ui/dock';
import { Chip, Confirm, Dialog, EmptyCard, IconAction, Round, RowsCard } from '../ui/parts';
import { SyncNotice } from '../ui/SyncNotice';

const KIND_TONES: Record<RepeatKind, 'cooking' | 'home' | 'money' | 'recipes'> = {
  chore: 'cooking',
  maintenance: 'home',
  plant: 'money',
  pet: 'recipes',
};

/** One recurring task: a round control, what it is and when it is due, and its actions. */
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
  const { t } = useTranslation();
  const hub = useHub();
  const [asking, setAsking] = useState(false);
  const { task } = routine;
  const { repeat } = task;
  const tone = KIND_TONES[repeat.kind];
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
  const toggle = () => {
    const tg = target();
    if (!tg) return;
    if (routine.dueNow) hub.tasks.check(tg, todayDay());
    else hub.tasks.uncheck(tg);
    hub.save();
  };
  const checked = repeat.checked
    ? t('routine-checked', { date: formatDay(repeat.checked, hub.formatLocale) })
    : t('routine-never');

  return (
    <View style={{ flexDirection: 'row', alignItems: 'flex-start', gap: space.s3 }}>
      <Round
        done={!routine.dueNow}
        tone={colors[tone]}
        label={routine.dueNow ? t('routine-check', { title: task.title }) : t('routine-undo', { title: task.title })}
        onPress={toggle}
      />
      <View style={{ flex: 1, gap: space.s1, alignItems: 'flex-start' }}>
        <Text style={{ fontWeight: '600' }}>{task.title}</Text>
        <Chip label={`${t(`routine-kind-${repeat.kind}`)}`} tone={colors[tone]} wash={colors[`${tone}-wash`]} />
        <Text style={[styles.meta, routine.lateDays > 0 && { color: colors.danger, fontWeight: '600' }]}>
          {[...(showSpace ? [spaceName] : []), status, t('routine-every', { count: repeat.every_days })].join(' · ')}
        </Text>
        <Text style={styles.meta}>{[checked, ...(routine.waiting && hub.offline ? [t('tasks-waiting')] : [])].join(' · ')}</Text>
        {task.note ? <Text style={styles.note}>{task.note}</Text> : null}
      </View>
      {onEdit ? (
        <View style={{ flexDirection: 'row', gap: space.s1 }}>
          <IconAction icon="edit" label={t('routine-edit', { title: task.title })} onPress={onEdit} />
          <IconAction icon="trash" danger label={t('routine-delete', { title: task.title })} onPress={() => setAsking(true)} />
        </View>
      ) : null}
      <Confirm
        visible={asking}
        title={t('routine-delete-title', { title: task.title })}
        note={t('routine-delete-note')}
        confirm={t('routine-delete-button')}
        cancel={t('routine-cancel')}
        onClose={() => setAsking(false)}
        onConfirm={() => {
          setAsking(false);
          const tg = target();
          if (tg) {
            hub.tasks.remove(tg);
            hub.save();
          }
        }}
      />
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

export function RoutinesScreen({ space: where }: { space: Space }) {
  const { t } = useTranslation();
  const hub = useHub();
  const tasks = hub.tasks;
  const day = todayDay();
  const [draft, setDraft] = useState<Draft | null>(null);
  const [error, setError] = useState<string | null>(null);
  const filters = useMemo(
    () => [
      { value: 'all', label: t('routine-filter-all') },
      ...repeatKinds.map((k) => ({ value: k as string, label: t(`routine-filter-${k}`) })),
    ],
    [t],
  );
  const { filter } = useDock({ onAdd: () => setDraft(blank), filters, filterLabel: t('routine-filter-label'), addLabel: t('routine-add') });
  tasks.filter = filter && filter !== 'all' ? (filter as RepeatKind) : null;

  const routines = tasks.routines(where, day);
  const todo = routines.filter((r) => r.dueNow);
  const later = routines.filter((r) => !r.dueNow);

  const close = () => {
    setDraft(null);
    setError(null);
  };

  const save = () => {
    if (!draft) return;
    const every = /^\d+$/.test(draft.every.trim()) ? Number(draft.every) : 0;
    const repeat = { kind: draft.kind, every_days: every };
    let refusal: string | null;
    if (draft.row === null) refusal = tasks.add(where, { title: draft.title, note: draft.note, repeat }, randomUUID(), []);
    else {
      const target = tasks.target(draft.row);
      refusal = target ? tasks.update(target, draft.title, draft.note, repeat) : null;
    }
    if (refusal) return setError(t(refusal === 'interval' ? 'error-task-interval' : refusal === 'note' ? 'error-task-note' : 'error-task-title'));
    close();
    hub.save();
  };

  const edit = (r: Routine) => () =>
    setDraft({ row: r.id, title: r.task.title, note: r.task.note ?? '', kind: r.task.repeat.kind, every: String(r.task.repeat.every_days) });
  // An empty section is one quiet line; the whole page empty is one card (#224).
  const list = (rows: Routine[], emptyKey: 'routine-empty-todo' | 'routine-empty-later') =>
    rows.length === 0 ? (
      <Text style={styles.note}>{t(emptyKey)}</Text>
    ) : (
      <RowsCard>
        {rows.map((r) => (
          <RoutineCard key={r.id} routine={r} today={day} onEdit={edit(r)} />
        ))}
      </RowsCard>
    );

  return (
    <View style={{ gap: space.s4 }}>
      <SyncNotice />
      <Dialog
        visible={draft !== null}
        title={draft?.row === null ? t('routine-add-heading') : t('routine-edit-heading')}
        error={error}
        onClose={close}
      >
        {draft ? (
          <>
            <Field label={t('tasks-field-title')} value={draft.title} onChangeText={(title) => setDraft({ ...draft, title })} />
            <Field label={t('profile-optional', { label: t('tasks-field-note') })} value={draft.note} onChangeText={(note) => setDraft({ ...draft, note })} />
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
            <View style={styles.row}>
              <Button primary label={draft.row === null ? t('routine-add') : t('routine-save')} onPress={save} />
              <Button outline label={t('routine-cancel')} onPress={close} />
            </View>
          </>
        ) : null}
      </Dialog>

      {todo.length + later.length === 0 ? (
        <EmptyCard icon="routine" title={t('routine-empty-title')} note={t('routine-empty-note')} />
      ) : (
        <>
          <Text style={styles.label}>{t('routine-section-todo')}</Text>
          {list(todo, 'routine-empty-todo')}
          <Text style={styles.label}>{t('routine-section-later')}</Text>
          {list(later, 'routine-empty-later')}
        </>
      )}
    </View>
  );
}
