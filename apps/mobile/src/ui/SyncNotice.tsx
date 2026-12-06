import { useTranslation } from 'react-i18next';


import { useHub } from '../data/hub';
import { Text, styles } from './kit';

/** Tells that the device is offline, and how many changes wait to be sent. */
export function SyncNotice() {
  const { t } = useTranslation();
  const hub = useHub();
  if (!hub.offline) return null;
  const count = hub.waiting;
  return (
    <Text accessibilityRole="alert" style={styles.muted}>
      {count > 0 ? t('tasks-sync-offline-waiting', { count }) : t('tasks-sync-offline')}
    </Text>
  );
}
