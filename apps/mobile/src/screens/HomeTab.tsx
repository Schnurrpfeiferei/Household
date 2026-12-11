// The Home tab (#181): the household's own things, Tasks, Calendar, Routines and the Library, each one tap away.
import { useTranslation } from 'react-i18next';
import { View } from 'react-native';

import type { RouteName } from '../nav';
import { SummaryCard } from '../ui/design';
import { space } from '../ui/kit';

const SECTIONS: { route: RouteName; icon: 'tasks' | 'calendar' | 'routine' | 'library'; title: string; note: string }[] = [
  { route: 'tasks', icon: 'tasks', title: 'screen-all-tasks', note: 'home-tab-tasks-note' },
  { route: 'calendar', icon: 'calendar', title: 'home-section-calendar', note: 'home-tab-calendar-note' },
  { route: 'routines', icon: 'routine', title: 'home-section-routines', note: 'home-tab-routines-note' },
  { route: 'library', icon: 'library', title: 'screen-library', note: 'home-tab-library-note' },
];

export function HomeTab({ onOpen }: { onOpen: (route: RouteName) => void }) {
  const { t } = useTranslation();
  return (
    <View style={{ gap: space.s4 }}>
      {SECTIONS.map((s) => (
        <SummaryCard key={s.route} icon={s.icon} tone="home" title={t(s.title)} lines={[t(s.note)]} onPress={() => onOpen(s.route)} />
      ))}
    </View>
  );
}
