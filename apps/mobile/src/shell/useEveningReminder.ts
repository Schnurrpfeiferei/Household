// Keeps the next evening reminder up to date while the app is open (household focus).
import { useEffect } from 'react';
import { useTranslation } from 'react-i18next';

import { useHub } from '../data/hub';
import { weekMeals } from '../screens/Kitchen';
import { dayOf, eveningReminder, nextEvening } from '../features/reminders';
import { loadReminderSetting, planReminder } from '../platform/reminders';
import { personal } from '../offline/collection';
import { HOUSEHOLD_FOCUS } from '../nav';

export function useEveningReminder(): void {
  const { t } = useTranslation();
  const hub = useHub();

  const at = nextEvening(new Date());
  const day = dayOf(at);
  // Meals of every space, so a household dinner counts however the person looks at the app.
  const dinnerPlanned = [personal, ...hub.households.map((h) => ({ kind: 'household', id: h.id }) as const)].some((s) => weekMeals(hub, s, day).some((m) => m.day === day));
  const openChores = hub.tasks.dueToday(day).length + hub.tasks.routines(null, day).length;
  const reminder = eveningReminder({ dinnerPlanned, openChores });
  const text = reminder === null ? null : reminder.kind === 'dinner' ? { title: t('notify-dinner-title'), body: t('notify-dinner-body') } : { title: t('notify-chores-title'), body: t('notify-chores-body', { count: reminder.count }) };
  const key = JSON.stringify([text, at.getTime()]);

  useEffect(() => {
    if (!HOUSEHOLD_FOCUS) return;
    let current = true;
    void loadReminderSetting().then((on) => {
      if (current) void planReminder(on ? text : null, at).catch(() => undefined);
    });
    return () => {
      current = false;
    };
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [key]);
}
