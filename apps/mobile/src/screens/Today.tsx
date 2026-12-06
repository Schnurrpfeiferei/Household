import { useTranslation } from 'react-i18next';
import { View } from 'react-native';

import { useHub } from '../data/hub';
import { plusDays, today } from '../features/text';
import { Card, Text, colors, space, styles } from '../ui/kit';
import { SyncNotice } from '../ui/SyncNotice';
import { RoutineCard } from './Routines';

/** What is due today or earlier from every space, and the next two days of the calendar. */
export function TodayScreen({ onOpenTask }: { onOpenTask: () => void }) {
  const { t } = useTranslation();
  const hub = useHub();
  const day = today();
  const tomorrow = plusDays(day, 1);
  const due = hub.tasks.dueToday(day);
  const routines = hub.tasks.routines(null, day);
  const empty = due.length + routines.length === 0;

  const entries = (d: string) =>
    hub.calendar.on(d, hub.offline).map((r) => (
      <View key={r.id} style={{ flexDirection: 'row', alignItems: 'center', gap: space.s3 }}>
        <View
          style={{
            borderRadius: 999,
            paddingHorizontal: space.s3,
            paddingVertical: space.s1,
            backgroundColor: colors[`${r.entry.color as 'recipes'}-wash`],
          }}
        >
          <Text style={{ color: colors[r.entry.color as 'recipes'], fontWeight: '600', fontSize: 12.5 }}>{t(`calendar-color-${r.entry.color}`)}</Text>
        </View>
        <Text style={styles.name}>{r.entry.title}</Text>
      </View>
    ));
  const todays = entries(day);
  const tomorrows = entries(tomorrow);

  return (
    <View style={{ gap: space.s4 }}>
      <SyncNotice />
      {empty ? (
        <Card flat>
          <Text style={styles.name}>{t('tasks-empty-today-title')}</Text>
          <Text style={styles.note}>{t('tasks-empty-today-note')}</Text>
        </Card>
      ) : (
        <Card>
          {hub.tasks.dueToday(day).map((r) => (
            <View key={r.id} style={{ gap: 2 }}>
              <Text style={styles.name} onPress={onOpenTask}>
                {r.task.title}
              </Text>
              {r.overdue ? <Text style={{ color: colors.danger }}>{t('tasks-overdue')}</Text> : null}
            </View>
          ))}
          {routines.map((r) => (
            <RoutineCard key={r.id} routine={r} today={day} showSpace />
          ))}
        </Card>
      )}
      <Card>
        <Text style={styles.label}>{t('calendar-today')}</Text>
        {todays.length ? todays : <Text style={styles.note}>{t('calendar-empty-today')}</Text>}
        <Text style={[styles.label, { marginTop: space.s2 }]}>{t('calendar-tomorrow')}</Text>
        {tomorrows.length ? tomorrows : <Text style={styles.note}>{t('calendar-empty-tomorrow')}</Text>}
      </Card>
    </View>
  );
}
