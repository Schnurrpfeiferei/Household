// The big figure of the editor, live: it waves, and a drag turns it. Web only
// for now; a phone shows the still picture (stage.native.tsx, decision 175).

import { lazy, Suspense, useEffect, useState } from 'react';
import { useTranslation } from 'react-i18next';
import { AccessibilityInfo, View } from 'react-native';

import { DEFAULT_LOOK, STARTER_WORN, type AvatarLook, type Worn } from '../features/avatar';
import { colors, ErrorText, radius, Text, styles } from '../ui/kit';
import { lookOf } from './look';

// three.js is only loaded when an editor opens.
const Scene = lazy(() => import('./AvatarScene').then((m) => ({ default: m.AvatarScene })));

export function AvatarStage({ look = DEFAULT_LOOK, worn = STARTER_WORN, height = 320 }: { look?: AvatarLook; worn?: Worn[]; height?: number }) {
  const { t } = useTranslation();
  const [ready, setReady] = useState(false);
  const [broken, setBroken] = useState(false);
  const [still, setStill] = useState(false);
  useEffect(() => {
    void AccessibilityInfo.isReduceMotionEnabled().then(setStill);
    const sub = AccessibilityInfo.addEventListener('reduceMotionChanged', setStill);
    return () => sub.remove();
  }, []);
  return (
    <View style={{ height, borderRadius: radius.large, overflow: 'hidden', backgroundColor: colors.sunken }} accessibilityLabel={t('avatar-a11y')} accessibilityRole="image">
      <Suspense fallback={null}>
        <Scene look={lookOf(look, worn)} still={still} onReady={() => setReady(true)} onError={() => setBroken(true)} />
      </Suspense>
      {!ready && !broken ? (
        <View pointerEvents="none" style={{ position: 'absolute', left: 0, right: 0, top: 0, bottom: 0, alignItems: 'center', justifyContent: 'center' }}>
          <Text style={styles.meta}>{t('avatar3d-loading')}</Text>
        </View>
      ) : null}
      {broken ? (
        <View style={{ position: 'absolute', left: 0, right: 0, top: 0, bottom: 0, alignItems: 'center', justifyContent: 'center' }}>
          <ErrorText>{t('avatar3d-error')}</ErrorText>
        </View>
      ) : null}
    </View>
  );
}
