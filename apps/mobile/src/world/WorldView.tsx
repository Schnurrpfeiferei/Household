// The world on the web (#159, #160, #253): the live island edge to edge, with a stick at the bottom left, the action
// button at the bottom right (only next to something to do) and a small close button at the top left. Nothing else:
// the world is a place to play, not a menu. A phone shows WorldView.native.tsx until native 3D is measured on a device.
import { lazy, Suspense, useEffect, useRef, useState } from 'react';
import { useTranslation } from 'react-i18next';
import { AccessibilityInfo, Animated, PanResponder, Platform, Pressable, View } from 'react-native';

import { DEFAULT_LOOK, STARTER_WORN, type AvatarLook, type Worn } from '../features/avatar';
import { lookOf } from '../avatar3d/look';
import { Icon, Text, colors, space, styles } from '../ui/kit';
import type { Place, RegionKey, WorldMap } from './map';
import { useWorldMode } from './mode';
import { stick, type Vec } from './motion';

// three.js is only loaded when the world opens.
const Scene = lazy(() => import('./WorldScene').then((m) => ({ default: m.WorldScene })));

const STICK = 56;

export interface WorldViewProps {
  map: WorldMap;
  look?: AvatarLook;
  worn?: Worn[];
  /** Leaves the world. */
  onClose?: () => void;
  /** The thing in reach was used. */
  onEnter: (place: Place) => void;
  /** Development only: the whole island from high above. */
  aerial?: boolean;
  /** Shows frames per second, for the spike's measurements. */
  showFps?: boolean;
  creature?: string;
  /** The kind of a chest that waits, shown in the village. */
  chest?: string | null;
}

/** Room above the controls for a phone's status bar and below for its home indicator. */
const EDGE = Platform.OS === 'web' ? space.s4 : space.s4 + 28;

export function WorldView({ map, look = DEFAULT_LOOK, worn = STARTER_WORN, onClose, onEnter, showFps, aerial, creature = '#f2a65a', chest = null }: WorldViewProps) {
  const { t } = useTranslation();
  const input = useRef<Vec>({ x: 0, z: 0 });
  const [knob, setKnob] = useState({ x: 0, y: 0 });
  const [near, setNear] = useState<Place | null>(null);
  const [fps, setFps] = useState(0);
  const [still, setStill] = useState(false);
  const [mode] = useWorldMode();
  // The name of a region shows for a moment when the avatar walks into it.
  const [region, setRegion] = useState<RegionKey | null>(null);
  const banner = useRef(new Animated.Value(0)).current;
  useEffect(() => {
    if (!region) return;
    banner.setValue(0);
    const show = Animated.sequence([
      Animated.timing(banner, { toValue: 1, duration: 400, useNativeDriver: true }),
      Animated.delay(1800),
      Animated.timing(banner, { toValue: 0, duration: 600, useNativeDriver: true }),
    ]);
    show.start();
    return () => show.stop();
  }, [region, banner]);
  useEffect(() => {
    void AccessibilityInfo.isReduceMotionEnabled().then(setStill);
    const sub = AccessibilityInfo.addEventListener('reduceMotionChanged', setStill);
    return () => sub.remove();
  }, []);

  // Arrow keys and WASD walk too, on a computer.
  useEffect(() => {
    if (typeof document === 'undefined') return;
    const held = new Set<string>();
    const apply = () => {
      const x = (held.has('ArrowRight') || held.has('d') ? 1 : 0) - (held.has('ArrowLeft') || held.has('a') ? 1 : 0);
      const z = (held.has('ArrowDown') || held.has('s') ? 1 : 0) - (held.has('ArrowUp') || held.has('w') ? 1 : 0);
      const l = Math.hypot(x, z) || 1;
      input.current = { x: x / l, z: z / l };
    };
    const down = (e: KeyboardEvent) => {
      const target = e.target as HTMLElement | null;
      if (target && (target.tagName === 'INPUT' || target.tagName === 'TEXTAREA')) return;
      held.add(e.key);
      apply();
    };
    const up = (e: KeyboardEvent) => {
      held.delete(e.key);
      apply();
    };
    document.addEventListener('keydown', down);
    document.addEventListener('keyup', up);
    return () => {
      document.removeEventListener('keydown', down);
      document.removeEventListener('keyup', up);
    };
  }, []);

  const responder = useRef(
    PanResponder.create({
      onStartShouldSetPanResponder: () => true,
      onMoveShouldSetPanResponder: () => true,
      onPanResponderMove: (_, g) => {
        input.current = stick(g.dx, g.dy, STICK);
        const l = Math.hypot(g.dx, g.dy);
        const k = l > STICK ? STICK / l : 1;
        setKnob({ x: g.dx * k, y: g.dy * k });
      },
      onPanResponderRelease: () => {
        input.current = { x: 0, z: 0 };
        setKnob({ x: 0, y: 0 });
      },
      onPanResponderTerminate: () => {
        input.current = { x: 0, z: 0 };
        setKnob({ x: 0, y: 0 });
      },
    }),
  ).current;

  return (
    <View
      accessibilityLabel={t('world-a11y')}
      style={{ flex: 1, overflow: 'hidden', backgroundColor: colors['world-wash'] }}
    >
      <Suspense
        fallback={
          <View style={{ flex: 1, alignItems: 'center', justifyContent: 'center' }}>
            <Text style={styles.meta}>{t('avatar3d-loading')}</Text>
          </View>
        }
      >
        <Scene
          map={map}
          look={lookOf(look, worn)}
          input={input}
          onNear={setNear}
          onRegion={setRegion}
          onFps={showFps ? setFps : undefined}
          still={still || mode === 'calm'}
          saver={mode === 'saver'}
          creature={creature}
          hour={new Date().getHours()}
          chest={chest}
          aerial={aerial}
        />
      </Suspense>
      <View
        {...responder.panHandlers}
        accessible
        accessibilityRole="adjustable"
        accessibilityLabel={t('world-stick')}
        style={{
          position: 'absolute',
          left: space.s5,
          bottom: EDGE + space.s2,
          width: STICK * 2,
          height: STICK * 2,
          borderRadius: STICK,
          backgroundColor: 'rgba(255,255,255,0.35)',
          alignItems: 'center',
          justifyContent: 'center',
        }}
      >
        <View style={{ width: 48, height: 48, borderRadius: 24, backgroundColor: colors.inverse, opacity: 0.85, transform: [{ translateX: knob.x }, { translateY: knob.y }] }} />
      </View>
      {near ? (
        <Pressable
          accessibilityRole="button"
          accessibilityLabel={t(`world-action-${near.key}`)}
          onPress={() => onEnter(near)}
          style={({ pressed }) => ({
            position: 'absolute',
            right: space.s5,
            bottom: EDGE + space.s5,
            minWidth: 72,
            height: 72,
            paddingHorizontal: space.s3,
            borderRadius: 36,
            backgroundColor: colors.inverse,
            alignItems: 'center',
            justifyContent: 'center',
            opacity: pressed ? 0.8 : 1,
          })}
        >
          <Text style={{ color: colors['on-inverse'] ?? '#fff', fontWeight: '600' }}>{t(`world-action-${near.key}`)}</Text>
        </Pressable>
      ) : null}
      {region ? (
        <Animated.View
          pointerEvents="none"
          accessibilityLiveRegion="polite"
          style={{ position: 'absolute', top: EDGE, left: 0, right: 0, alignItems: 'center', opacity: banner, transform: [{ translateY: banner.interpolate({ inputRange: [0, 1], outputRange: [-8, 0] }) }] }}
        >
          <Text style={{ color: '#fff', fontSize: 20, fontWeight: '600', textShadowColor: 'rgba(0,0,0,0.45)', textShadowRadius: 6, textShadowOffset: { width: 0, height: 1 } }}>{t(`world-region-${region}`)}</Text>
        </Animated.View>
      ) : null}
      {onClose ? (
        <Pressable
          accessibilityRole="button"
          accessibilityLabel={t('world-close')}
          onPress={onClose}
          hitSlop={8}
          style={({ pressed }) => ({
            position: 'absolute',
            top: EDGE,
            left: space.s4,
            width: 40,
            height: 40,
            borderRadius: 20,
            backgroundColor: 'rgba(255,255,255,0.7)',
            alignItems: 'center',
            justifyContent: 'center',
            opacity: pressed ? 0.7 : 1,
          })}
        >
          <Icon name="close" size={20} color="#1d2433" />
        </Pressable>
      ) : null}
      {showFps ? (
        <View style={{ position: 'absolute', top: EDGE, right: space.s2, paddingHorizontal: space.s2, borderRadius: 8, backgroundColor: 'rgba(0,0,0,0.5)' }}>
          <Text style={{ color: '#fff' }}>{t('world-fps', { fps })}</Text>
        </View>
      ) : null}
    </View>
  );
}
