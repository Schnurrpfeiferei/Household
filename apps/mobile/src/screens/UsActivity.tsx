// The top of the Us tab (household focus): the household's pet, how many chores each person did
// this week, and the latest ones. It reads the server's log; offline it shows nothing.
import { useEffect, useState } from 'react';
import { useTranslation } from 'react-i18next';
import { View } from 'react-native';

import { api } from '../api/client';
import { useHub } from '../data/hub';
import { ago, barsFor, petMood, streak, total, type ActivityResponse } from '../features/activity';
import type { Space } from '../offline/collection';
import { Avatar, type Person } from '../ui/Avatar';
import { CreatureArt } from '../ui/CreatureArt';
import { Text, colors, radius, space as gap, styles } from '../ui/kit';

const display = (p: Person | undefined): string => p?.first_name || p?.name || '';

export function UsActivity({ space, people }: { space: Space; people: Person[] }) {
  const { t, i18n } = useTranslation();
  const hub = useHub();
  const household = space.kind === 'household' ? space.id : null;
  const [week, setWeek] = useState<ActivityResponse | null>(null);
  const [month, setMonth] = useState<ActivityResponse | null>(null);
  // Ticking a chore anywhere changes the number of done tasks, which asks the server again.
  const doneCount =
    household === null ? 0 : hub.tasks.rows(space, '9999-12-31').filter((r) => r.task.done).length + hub.tasks.routines(space, '9999-12-31').filter((r) => !r.dueNow).length;

  useEffect(() => {
    if (household === null || hub.offline) return;
    let current = true;
    const load = async () => {
      try {
        const [w, m] = await Promise.all([api.activity(7), api.activity(31)]);
        if (current) {
          setWeek(w);
          setMonth(m);
        }
      } catch {
        // Offline or older server: the section simply stays empty.
      }
    };
    void load();
    return () => {
      current = false;
    };
  }, [household, hub.offline, doneCount]);

  if (household === null || !week || !month) return null;
  const bars = barsFor(week.counts, household, people.map((p) => p.id));
  const count = total(week.counts, household);
  const days = streak(month.entries, household, month.now, -new Date().getTimezoneOffset());
  const mood = petMood(count, days);
  const who = (id: number) => people.find((p) => p.id === id);
  const relative = new Intl.RelativeTimeFormat(i18n.language, { numeric: 'auto' });
  const recent = week.entries.filter((e) => e.household === household).slice(0, 4);

  return (
    <View style={{ gap: gap.s4 }}>
      <View style={[styles.card, { flexDirection: 'row', alignItems: 'center', gap: gap.s3 }]}>
        <View style={{ opacity: mood === 'sleepy' ? 0.55 : 1 }}>
          <CreatureArt species="pebblet" rarity="common" size={88} />
        </View>
        <View style={{ flex: 1, gap: gap.s1 }}>
          <Text accessibilityRole="header" style={styles.subheading}>{t('us-pet-name')}</Text>
          <Text style={styles.note}>{t(`us-pet-${mood}`, { pet: t('us-pet-name') })}</Text>
          {days > 0 ? <Text style={styles.meta}>{t('us-streak', { count: days })}</Text> : null}
        </View>
      </View>

      <View style={{ gap: gap.s2 }}>
        <Text accessibilityRole="header" style={styles.label}>{t('us-week-title')}</Text>
        <View style={[styles.card, { gap: gap.s3 }]}>
          {bars.map((b) => (
            <View key={b.user} style={{ flexDirection: 'row', alignItems: 'center', gap: gap.s3 }} accessible accessibilityLabel={t('us-bar-a11y', { name: display(who(b.user)), count: b.count })}>
              <Avatar person={who(b.user) ?? { id: b.user }} size={32} />
              <View style={{ flex: 1, gap: 4 }}>
                <Text style={styles.meta}>{display(who(b.user))}</Text>
                <View style={{ height: 10, borderRadius: radius.small, backgroundColor: colors.sunken, overflow: 'hidden' }}>
                  <View style={{ height: 10, width: `${Math.round(b.share * 100)}%`, backgroundColor: colors.inverse, borderRadius: radius.small }} />
                </View>
              </View>
              <Text style={[styles.meta, { minWidth: 24, textAlign: 'right' }]}>{b.count}</Text>
            </View>
          ))}
          {count === 0 ? <Text style={styles.meta}>{t('us-nobody')}</Text> : null}
        </View>
      </View>

      {recent.length > 0 ? (
        <View style={{ gap: gap.s2 }}>
          <Text accessibilityRole="header" style={styles.label}>{t('us-recent')}</Text>
          <View style={[styles.card, { gap: gap.s2 }]}>
            {recent.map((e, i) => {
              const { value, unit } = ago(e.at, week.now);
              return (
                <Text key={`${e.task}-${e.at}-${i}`} style={styles.note}>
                  {t('us-did', { name: display(who(e.user)), title: e.title })} · {relative.format(value, unit)}
                </Text>
              );
            })}
          </View>
        </View>
      ) : null}
    </View>
  );
}
