// A house's room on the web (#257): the live 3D room, loaded lazily. A phone shows HouseView.native.tsx, a flat plan
// of the same room, until native 3D is measured on a device.
import { lazy, Suspense } from 'react';
import { View } from 'react-native';

import type { HouseSceneProps } from './HouseScene';

const Scene = lazy(() => import('./HouseScene').then((m) => ({ default: m.HouseScene })));

export function HouseView(props: HouseSceneProps) {
  // The screen's loading screen covers the room until it is ready, so the fallback stays empty.
  return (
    <Suspense fallback={<View style={{ flex: 1 }} />}>
      <Scene {...props} />
    </Suspense>
  );
}
