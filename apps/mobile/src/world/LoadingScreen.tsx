// The loading screen (#316): covers a 3D scene until every model it draws has loaded, so nothing pops in from a
// placeholder. A sky-coloured card with the place's name, a little island that bobs on the waves, a progress bar
// and a tip that changes every few seconds. It fades out when the scene is ready, and lifts after a time limit
// even if a model never answers, so the world can never stay hidden.
import { useEffect, useRef, useState } from 'react';
import { useTranslation } from 'react-i18next';
import { AccessibilityInfo, Animated, Easing, View } from 'react-native';

import { Text, space } from '../ui/kit';

const TIPS = 6;
/** The longest the cover stays, in milliseconds. */
const LIMIT = 25000;

export function LoadingScreen({ ready, progress, title, tips = 'world' }: { ready: boolean; progress: number; title: string; tips?: 'world' | 'house' }) {
  const { t } = useTranslation();
  const fade = useRef(new Animated.Value(1)).current;
  const bob = useRef(new Animated.Value(0)).current;
  const bar = useRef(new Animated.Value(0)).current;
  const [gone, setGone] = useState(false);
  const [late, setLate] = useState(false);
  const [tip, setTip] = useState(() => Math.floor(Math.random() * TIPS));

  useEffect(() => {
    const timer = setTimeout(() => setLate(true), LIMIT);
    const tips = setInterval(() => setTip((n) => (n + 1) % TIPS), 3500);
    let still = false;
    void AccessibilityInfo.isReduceMotionEnabled().then((v) => (still = v)).then(() => {
      if (still) return;
      Animated.loop(
        Animated.sequence([
          Animated.timing(bob, { toValue: 1, duration: 1100, easing: Easing.inOut(Easing.sin), useNativeDriver: true }),
          Animated.timing(bob, { toValue: 0, duration: 1100, easing: Easing.inOut(Easing.sin), useNativeDriver: true }),
        ]),
      ).start();
    });
    return () => {
      clearTimeout(timer);
      clearInterval(tips);
      bob.stopAnimation();
    };
  }, [bob]);

  useEffect(() => {
    Animated.timing(bar, { toValue: Math.max(0, Math.min(1, progress)), duration: 250, useNativeDriver: false }).start();
  }, [progress, bar]);

  const done = ready || late;
  useEffect(() => {
    if (!done) return;
    Animated.timing(fade, { toValue: 0, duration: 450, delay: 120, useNativeDriver: true }).start(() => setGone(true));
  }, [done, fade]);

  if (gone) return null;
  const percent = Math.round(Math.max(0, Math.min(1, progress)) * 100);
  return (
    <Animated.View
      pointerEvents={done ? 'none' : 'auto'}
      accessibilityRole="progressbar"
      accessibilityLabel={t('loading-a11y', { title })}
      accessibilityValue={{ min: 0, max: 100, now: percent }}
      style={{ position: 'absolute', top: 0, left: 0, right: 0, bottom: 0, opacity: fade, backgroundColor: tips === 'house' ? '#3a3350' : '#8fd3ee', alignItems: 'center', justifyContent: 'center', padding: space.s6 }}
    >
      {/* A sun and two clouds, then the island bobbing on its wave. */}
      <View pointerEvents="none" style={{ position: 'absolute', top: '12%', right: '16%', width: 64, height: 64, borderRadius: 32, backgroundColor: tips === 'house' ? '#f6d88a' : '#ffe27a', opacity: 0.9 }} />
      <View pointerEvents="none" style={{ position: 'absolute', top: '18%', left: '12%', width: 110, height: 34, borderRadius: 17, backgroundColor: 'rgba(255,255,255,0.75)' }} />
      <View pointerEvents="none" style={{ position: 'absolute', top: '26%', left: '58%', width: 80, height: 26, borderRadius: 13, backgroundColor: 'rgba(255,255,255,0.6)' }} />
      <Animated.View style={{ alignItems: 'center', transform: [{ translateY: bob.interpolate({ inputRange: [0, 1], outputRange: [0, -10] }) }, { rotate: bob.interpolate({ inputRange: [0, 1], outputRange: ['-2deg', '2deg'] }) }] }}>
        {tips === 'house' ? (
          <View style={{ alignItems: 'center' }}>
            <View style={{ width: 0, height: 0, borderLeftWidth: 52, borderRightWidth: 52, borderBottomWidth: 40, borderLeftColor: 'transparent', borderRightColor: 'transparent', borderBottomColor: '#d9574a' }} />
            <View style={{ width: 84, height: 58, backgroundColor: '#f3d98b', alignItems: 'center', justifyContent: 'flex-end' }}>
              <View style={{ width: 22, height: 32, borderTopLeftRadius: 11, borderTopRightRadius: 11, backgroundColor: '#8a5a3b' }} />
            </View>
          </View>
        ) : (
          <View style={{ alignItems: 'center' }}>
            <View style={{ flexDirection: 'row', alignItems: 'flex-end', gap: 6, marginBottom: -6, zIndex: 1 }}>
              <View style={{ width: 22, height: 34, borderRadius: 11, backgroundColor: '#4f9a4f' }} />
              <View style={{ width: 30, height: 46, borderRadius: 15, backgroundColor: '#3f7d4e' }} />
              <View style={{ width: 26, height: 30, borderTopLeftRadius: 4, borderTopRightRadius: 4, backgroundColor: '#f3d98b' }} />
            </View>
            <View style={{ width: 150, height: 34, borderRadius: 17, backgroundColor: '#9fd17f', borderBottomWidth: 8, borderBottomColor: '#ecd9a6' }} />
          </View>
        )}
      </Animated.View>
      <View style={{ width: 220, height: 14, borderRadius: 7, marginTop: -4, backgroundColor: tips === 'house' ? 'rgba(255,255,255,0.12)' : 'rgba(255,255,255,0.45)' }} />
      <Text accessibilityRole="header" style={{ marginTop: space.s5, fontSize: 26, fontWeight: '700', color: '#fff', textShadowColor: 'rgba(0,0,0,0.25)', textShadowRadius: 6, textAlign: 'center' }}>
        {title}
      </Text>
      <View style={{ marginTop: space.s4, width: 240, height: 12, borderRadius: 6, backgroundColor: 'rgba(255,255,255,0.35)', overflow: 'hidden' }}>
        <Animated.View style={{ height: 12, borderRadius: 6, backgroundColor: '#fff', width: bar.interpolate({ inputRange: [0, 1], outputRange: ['4%', '100%'] }) }} />
      </View>
      <Text style={{ marginTop: space.s2, color: '#fff', fontWeight: '600' }}>{t('loading-percent', { percent })}</Text>
      <Text style={{ marginTop: space.s5, color: '#fff', textAlign: 'center', maxWidth: 320, opacity: 0.95 }}>{t(`loading-tip-${tips}-${tip + 1}`)}</Text>
    </Animated.View>
  );
}
