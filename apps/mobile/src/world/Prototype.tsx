// The world spike's page (#159), for development: the village with the frame rate shown.
import { useState } from 'react';
import { useTranslation } from 'react-i18next';
import { View, useWindowDimensions } from 'react-native';

import { useHub } from '../data/hub';
import { Text, space, styles } from '../ui/kit';
import { VILLAGE } from './map';
import { WorldView } from './WorldView';

export function WorldPrototype() {
  const { t } = useTranslation();
  const hub = useHub();
  const { height } = useWindowDimensions();
  const [entered, setEntered] = useState<string | null>(null);
  return (
    <View style={{ gap: space.s3 }}>
      <Text style={styles.note}>{t('world-prototype-note')}</Text>
      <WorldView map={VILLAGE} look={hub.avatar.data?.look} worn={hub.avatar.data?.worn} height={Math.max(420, height - 260)} showFps onEnter={(key) => setEntered(key)} />
      {entered ? <Text accessibilityRole="alert">{t('world-entered', { place: t(`world-place-${entered}`) })}</Text> : null}
    </View>
  );
}
