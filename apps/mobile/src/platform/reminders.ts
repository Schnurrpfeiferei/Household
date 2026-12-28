// Schedules the evening reminder on the device. Local notifications cannot look at the data
// when they fire, so the app plans the next one whenever it is open: it says what was true
// the last time the app looked. On the web nothing is scheduled.
import AsyncStorage from '@react-native-async-storage/async-storage';
import { Platform } from 'react-native';

const KEY = 'household.evening-reminder';
const ID = 'household-evening';

export const loadReminderSetting = async (): Promise<boolean> => (await AsyncStorage.getItem(KEY)) === 'on';
export const saveReminderSetting = (on: boolean): Promise<void> => AsyncStorage.setItem(KEY, on ? 'on' : 'off');

/** Asks for permission if it has not been asked. True when notifications may be shown. */
export async function allowReminders(): Promise<boolean> {
  if (Platform.OS === 'web') return false;
  const Notifications = await import('expo-notifications');
  const have = await Notifications.getPermissionsAsync();
  if (have.granted) return true;
  if (!have.canAskAgain) return false;
  return (await Notifications.requestPermissionsAsync()).granted;
}

/** Plans the one reminder at `at` with this text, or cancels it when `content` is null. */
export async function planReminder(content: { title: string; body: string } | null, at: Date): Promise<void> {
  if (Platform.OS === 'web') return;
  const Notifications = await import('expo-notifications');
  await Notifications.cancelScheduledNotificationAsync(ID).catch(() => undefined);
  if (!content) return;
  await Notifications.scheduleNotificationAsync({
    identifier: ID,
    content,
    trigger: { type: Notifications.SchedulableTriggerInputTypes.DATE, date: at },
  });
}
