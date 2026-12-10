// The world on the web (#159, #160): the live island with a stick at the bottom left and the action button at the
// bottom right, both in reach of a thumb. A phone shows WorldView.native.tsx until native 3D is measured on a device.
import { lazy, Suspense, useEffect, useRef, useState } from 'react';
import { useTranslation } from 'react-i18next';
import AsyncStorage from '@react-native-async-storage/async-storage';
import { AccessibilityInfo, PanResponder, Pressable, View } from 'react-native';

import { DEFAULT_LOOK, STARTER_WORN, type AvatarLook, type Worn } from '../features/avatar';
import { lookOf } from '../avatar3d/look';
import { ChipFilter } from '../ui/design';
import { Text, colors, radius, space, styles } from '../ui/kit';
import type { Place, WorldMap } from './map';
import { stick, type Vec } from './motion';

// three.js is only loaded when the world opens.
const Scene = lazy(() => import('./WorldScene').then((m) => ({ default: m.WorldScene })));

const STICK = 56;

export interface WorldViewProps {
  map: WorldMap;
  look?: AvatarLook;
  worn?: Worn[];
  height: number;
  /** The building in reach was entered. */
  onEnter: (place: Place['key']) => void;
  /** Shows frames per second, for the spike's measurements. */
  showFps?: boolean;
  creature?: string;
  /** The kind of a chest that waits, shown in the village. */
  chest?: string | null;
  /** Chests waiting and creatures collected, for the small display at the top. */
  hud?: { chests: number; creatures: number };
}

/** How the world is drawn: full, battery saver (30 fps, fewer pixels) or calm (nothing moves on its own). */
export type WorldMode = 'full' | 'saver' | 'calm';
const MODE_KEY = 'world-mode';

export function WorldView({ map, look = DEFAULT_LOOK, worn = STARTER_WORN, height, onEnter, showFps, creature = '#f2a65a', chest = null, hud }: WorldViewProps) {
  const { t } = useTranslation();
  const input = useRef<Vec>({ x: 0, z: 0 });
  const [knob, setKnob] = useState({ x: 0, y: 0 });
  const [near, setNear] = useState<Place | null>(null);
  const [fps, setFps] = useState(0);
  const [still, setStill] = useState(false);
  const [mode, setMode] = useState<WorldMode>('full');
  useEffect(() => {
    void AsyncStorage.getItem(MODE_KEY).then((m) => (m === 'saver' || m === 'calm' ? setMode(m) : undefined));
  }, []);
  const chooseMode = (m: WorldMode) => {
    setMode(m);
    void AsyncStorage.setItem(MODE_KEY, m);
  };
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

  const places = [...(chest ? [{ key: 'chest' as const }] : []), ...map.places];
  return (
    <View style={{ gap: space.s3 }}>
    <View
      accessibilityLabel={t('world-a11y', { places: places.map((p) => t(`world-place-${p.key}`)).join(', ') })}
      style={{ height, borderRadius: radius.large, overflow: 'hidden', backgroundColor: colors['world-wash'] }}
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
          onFps={showFps ? setFps : undefined}
          still={still || mode === 'calm'}
          saver={mode === 'saver'}
          creature={creature}
          hour={new Date().getHours()}
          chest={chest}
        />
      </Suspense>
      <View
        {...responder.panHandlers}
        accessible
        accessibilityRole="adjustable"
        accessibilityLabel={t('world-stick')}
        style={{
          position: 'absolute',
          left: space.s4,
          bottom: space.s4,
          width: STICK * 2,
          height: STICK * 2,
          borderRadius: STICK,
          backgroundColor: 'rgba(255,255,255,0.45)',
          alignItems: 'center',
          justifyContent: 'center',
        }}
      >
        <View style={{ width: 48, height: 48, borderRadius: 24, backgroundColor: colors.inverse, opacity: 0.85, transform: [{ translateX: knob.x }, { translateY: knob.y }] }} />
      </View>
      {near ? (
        <Pressable
          accessibilityRole="button"
          accessibilityLabel={t('world-enter', { place: t(`world-place-${near.key}`) })}
          onPress={() => onEnter(near.key)}
          style={({ pressed }) => ({
            position: 'absolute',
            right: space.s4,
            bottom: space.s4 + 20,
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
          <Text style={{ color: colors['on-inverse'] ?? '#fff', fontWeight: '600' }}>{t(`world-place-${near.key}`)}</Text>
        </Pressable>
      ) : null}
      {hud ? (
        <View pointerEvents="none" style={{ position: 'absolute', top: space.s2, left: space.s2, flexDirection: 'row', gap: space.s2 }}>
          <Text style={{ color: '#fff', backgroundColor: 'rgba(0,0,0,0.45)', paddingHorizontal: space.s2, borderRadius: 8 }}>{t('world-hud-chests', { count: hud.chests })}</Text>
          <Text style={{ color: '#fff', backgroundColor: 'rgba(0,0,0,0.45)', paddingHorizontal: space.s2, borderRadius: 8 }}>{t('world-hud-creatures', { count: hud.creatures })}</Text>
        </View>
      ) : null}
      {showFps ? (
        <View style={{ position: 'absolute', top: space.s2, right: space.s2, paddingHorizontal: space.s2, borderRadius: 8, backgroundColor: 'rgba(0,0,0,0.5)' }}>
          <Text style={{ color: '#fff' }}>{t('world-fps', { fps })}</Text>
        </View>
      ) : null}
    </View>
      <View style={[styles.row, { flexWrap: 'wrap' }]}>
        {places.map((p) => (
          <Pressable
            key={p.key}
            accessibilityRole="button"
            accessibilityLabel={t('world-enter', { place: t(`world-place-${p.key}`) })}
            onPress={() => onEnter(p.key)}
            style={({ pressed }) => ({ minHeight: 44, paddingHorizontal: space.s4, borderRadius: 22, backgroundColor: colors.surface, justifyContent: 'center', opacity: pressed ? 0.7 : 1 })}
          >
            <Text style={styles.name}>{t(`world-place-${p.key}`)}</Text>
          </Pressable>
        ))}
      </View>
      <ChipFilter<WorldMode>
        label={t('world-mode')}
        value={mode}
        options={[
          { value: 'full', label: t('world-mode-full') },
          { value: 'saver', label: t('world-mode-saver') },
          { value: 'calm', label: t('world-mode-calm') },
        ]}
        onChange={chooseMode}
      />
    </View>
  );
}