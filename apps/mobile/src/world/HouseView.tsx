// A house's room on the web (#257): the live 3D room, loaded lazily. A phone shows HouseView.native.tsx, a flat plan
// of the same room, until native 3D is measured on a device.
import { lazy, Suspense } from 'react';
import { useTranslation } from 'react-i18next';
import { View } from 'react-native';

import { Text, styles } from '../ui/kit';
import type { HouseSceneProps } from './HouseScene';

const Scene = lazy(() => import('./HouseScene').then((m) => ({ default: m.HouseScene })));

export function HouseView(props: HouseSceneProps) {
  const { t } = useTranslation();
  return (
    <Suspense
      fallback={
        <View style={{ flex: 1, alignItems: 'center', justifyContent: 'center' }}>
          <Text style={styles.meta}>{t('avatar3d-loading')}</Text>
        </View>
      }
    >
      <Scene {...props} />
    </Suspense>
  );
}
