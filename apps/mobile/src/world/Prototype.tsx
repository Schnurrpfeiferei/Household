// The world spike's page (#159), for development: the village with the frame rate shown.
import { useState } from 'react';
import { useTranslation } from 'react-i18next';
import { View, useWindowDimensions } from 'react-native';

import { useHub } from '../data/hub';
import { Button, Text, space, styles } from '../ui/kit';
import { ISLAND } from './map';
import { WorldView } from './WorldView';

export function WorldPrototype() {
  const { t } = useTranslation();
  const hub = useHub();
  const { height } = useWindowDimensions();
  const [entered, setEntered] = useState<string | null>(null);
  const [aerial, setAerial] = useState(false);
  return (
    <View style={{ gap: space.s3 }}>
      <Text style={styles.note}>{t('world-prototype-note')}</Text>
      <View style={{ height: Math.max(420, height - 260) }}>
        <WorldView map={ISLAND} look={hub.avatar.data?.look} worn={hub.avatar.data?.worn} showFps aerial={aerial} onEnter={(place) => setEntered(place.key)} />
      </View>
      <Button outline label={t('world-aerial')} onPress={() => setAerial((a) => !a)} />
      {entered ? <Text accessibilityRole="alert">{t('world-entered', { place: t(`world-action-${entered}`) })}</Text> : null}
    </View>
  );
}
