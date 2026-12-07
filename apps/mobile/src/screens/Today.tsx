import { useTranslation } from 'react-i18next';
import { View } from 'react-native';

import { useHub } from '../data/hub';
import { dueBills } from '../features/bills';
import { formatDay, plusDays, today } from '../features/text';
import { Card, Text, colors, space, styles } from '../ui/kit';
import { useDock } from '../ui/dock';
import { Chip, EmptyCard, RowsCard } from '../ui/parts';
import { SyncNotice } from '../ui/SyncNotice';
import { AvatarCard } from './AvatarEditor';
import { CompanionCard, QuestsCard } from './Rewards';
import { RoutineCard } from './Routines';
import { TaskItem } from './Tasks';

/** What is due today or earlier from every space, and the next two days of the calendar. */
export function TodayScreen({ onAdd, onRewards, onAvatar }: { onAdd?: () => void; onRewards?: () => void; onAvatar?: () => void }) {
  const { t, i18n } = useTranslation();
  const hub = useHub();
  const day = today();
  useDock({ onAdd, addLabel: t('quick-add') });
  const due = hub.tasks.dueToday(day);
  const routines = hub.tasks.routines(null, day).filter((r) => r.dueNow);
  const meals = hub.meals.onDay(day, hub.offline);
  const shopping = hub.shoppingItems.withOpen();
  const bills = dueBills(hub.bills.rows(null, false), day);
  const billsDue = [...bills.overdue, ...bills.today];
  const empty = due.length + routines.length + shopping.length + meals.length + billsDue.length === 0;

  const entries = (d: string, emptyKey: string) => {
    const rows = hub.calendar.on(d, hub.offline);
    if (rows.length === 0) return <Text style={styles.note}>{t(emptyKey)}</Text>;
    return rows.map((r) => (
      <View key={r.id} style={{ flexDirection: 'row', alignItems: 'center', gap: space.s3 }}>
        <Chip label={t(`calendar-color-${r.entry.color}`)} tone={colors[r.entry.color as 'recipes']} wash={colors[`${r.entry.color as 'recipes'}-wash`]} />
        <Text style={{ flex: 1 }}>{r.entry.title}</Text>
      </View>
    ));
  };

  return (
    <View style={{ gap: space.s4 }}>
      <SyncNotice />
      {onAvatar ? <AvatarCard onOpen={onAvatar} /> : null}
      {onRewards ? <QuestsCard onOpen={onRewards} /> : null}
      {onRewards ? <CompanionCard onOpen={onRewards} /> : null}
      {routines.length > 0 ? (
        <RowsCard>
          {routines.map((r) => (
            <RoutineCard key={r.id} routine={r} today={day} showSpace />
          ))}
        </RowsCard>
      ) : null}
      {due.length > 0 ? (
        <RowsCard>
          {due.map((r) => (
            <TaskItem key={r.id} row={r} showSpace />
          ))}
        </RowsCard>
      ) : null}
      {meals.length > 0 ? (
        <Card>
          <Text style={styles.label}>{t('plan-today')}</Text>
          {meals.flatMap((p) =>
            p.rows.map((m) => (
              <Text key={m.id}>{t('plan-today-line', { slot: t(`plan-slot-${m.slot}`), title: m.title, count: m.servings })}</Text>
            )),
          )}
        </Card>
      ) : null}
      {billsDue.length > 0 ? (
        <Card>
          <Text style={styles.label}>{t('bills-today')}</Text>
          {billsDue.map((b) => (
            <Text key={b.id}>{t(b.due < day ? 'bills-today-overdue-line' : 'bills-today-line', { name: b.name, date: formatDay(b.due, i18n.language) })}</Text>
          ))}
        </Card>
      ) : null}
      {shopping.length > 0 ? (
        <Card>
          <Text style={styles.label}>{t('shopping-today')}</Text>
          {shopping.map((l) => (
            <Text key={l.id}>{t('shopping-today-line', { name: l.name, count: l.open })}</Text>
          ))}
        </Card>
      ) : null}
      <Card>
        <Text style={styles.label}>{t('calendar-today')}</Text>
        {entries(day, 'calendar-empty-today')}
        <Text style={[styles.label, { marginTop: space.s2 }]}>{t('calendar-tomorrow')}</Text>
        {entries(plusDays(day, 1), 'calendar-empty-tomorrow')}
      </Card>
      {empty ? <EmptyCard title={t('tasks-empty-today-title')} note={t('tasks-empty-today-note')} /> : null}
    </View>
  );
}
