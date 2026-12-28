// The Home tab (#181): the household's own things, Tasks, Calendar, Routines and the Library, each one tap away.
// Each card shows where it stands, like the cards of Kitchen and Money (#308).
import { useTranslation } from 'react-i18next';
import { View } from 'react-native';

import { useHub } from '../data/hub';
import { today } from '../features/text';
import { HOUSEHOLD_FOCUS, type RouteName } from '../nav';
import { sameSpace, type Space } from '../offline/collection';
import type { Person } from '../ui/Avatar';
import { SummaryCard } from '../ui/design';
import { UsActivity } from './UsActivity';
import { space as gap } from '../ui/kit';

const SECTIONS: { route: RouteName; icon: 'tasks' | 'calendar' | 'routine' | 'library' | 'money'; title: string; note: string }[] = [
  { route: 'tasks', icon: 'tasks', title: 'screen-all-tasks', note: 'home-tab-tasks-note' },
  { route: 'calendar', icon: 'calendar', title: 'home-section-calendar', note: 'home-tab-calendar-note' },
  { route: 'routines', icon: 'routine', title: 'home-section-routines', note: 'home-tab-routines-note' },
  { route: 'library', icon: 'library', title: 'screen-library', note: 'home-tab-library-note' },
];

/** With the household focus, Money sits here: bills due and who owes whom are things a home shares. */
const MONEY = { route: 'money' as RouteName, icon: 'money' as const, title: 'area-money', note: 'home-tab-money-note' };

export function HomeTab({ space, people, onOpen }: { space: Space; people: Person[]; onOpen: (route: RouteName) => void }) {
  const { t } = useTranslation();
  const hub = useHub();
  const day = today();

  const open = hub.tasks.rows(space, day).filter((r) => !r.task.done).length;
  const events = hub.calendar.entries().filter((e) => e.data.day === day && sameSpace(e.data.space, space)).length;
  const due = hub.tasks.routines(space, day).filter((r) => r.dueNow).length;
  const kept =
    hub.notes.rows(space, '', false).length +
    hub.contacts.rows(space, '', false).total +
    hub.inventory.rows(space, '', false).total +
    hub.wishes.sections(space, '', false).reduce((n, s) => n + s.wishes.length, 0);

  const values: Record<string, string> = {
    tasks: open ? t('today-open', { count: open }) : t('home-tab-tasks-none'),
    calendar: events ? t('home-tab-calendar-today', { count: events }) : t('home-tab-calendar-none'),
    routines: due ? t('home-tab-routines-due', { count: due }) : t('home-tab-routines-none'),
    library: t('library-count', { count: kept }),
    money: t('home-tab-money-value'),
  };

  return (
    <View style={{ gap: gap.s4 }}>
      {HOUSEHOLD_FOCUS ? <UsActivity space={space} people={people} /> : null}
      {(HOUSEHOLD_FOCUS ? [SECTIONS[0], SECTIONS[1], SECTIONS[2], MONEY, SECTIONS[3]] : SECTIONS).map((s) => (
        <SummaryCard key={s.route} icon={s.icon} tone="home" title={t(s.title)} value={values[s.route]} lines={[t(s.note)]} onPress={() => onOpen(s.route)} />
      ))}
    </View>
  );
}
