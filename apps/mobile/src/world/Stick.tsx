// A walking stick for a 3D scene (#315): drag to walk, and the arrow keys or WASD on a computer. It writes the
// direction into `input`, which the scene reads every frame.
import { useEffect, useRef, useState, type MutableRefObject } from 'react';
import { useTranslation } from 'react-i18next';
import { PanResponder, View } from 'react-native';

import { colors } from '../ui/kit';
import { stick, type Vec } from './motion';

const SIZE = 56;

/** Arrow keys and WASD walk too, on a computer. */
export function useKeys(input: MutableRefObject<Vec>) {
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
  }, [input]);
}

export function Stick({ input, left, bottom }: { input: MutableRefObject<Vec>; left: number; bottom: number }) {
  const { t } = useTranslation();
  const [knob, setKnob] = useState({ x: 0, y: 0 });
  const stop = () => {
    input.current = { x: 0, z: 0 };
    setKnob({ x: 0, y: 0 });
  };
  const responder = useRef(
    PanResponder.create({
      onStartShouldSetPanResponder: () => true,
      onMoveShouldSetPanResponder: () => true,
      onPanResponderMove: (_, g) => {
        input.current = stick(g.dx, g.dy, SIZE);
        const l = Math.hypot(g.dx, g.dy);
        const k = l > SIZE ? SIZE / l : 1;
        setKnob({ x: g.dx * k, y: g.dy * k });
      },
      onPanResponderRelease: stop,
      onPanResponderTerminate: stop,
    }),
  ).current;
  return (
    <View
      {...responder.panHandlers}
      accessible
      accessibilityRole="adjustable"
      accessibilityLabel={t('world-stick')}
      style={{ position: 'absolute', left, bottom, width: SIZE * 2, height: SIZE * 2, borderRadius: SIZE, backgroundColor: 'rgba(255,255,255,0.3)', alignItems: 'center', justifyContent: 'center' }}
    >
      <View style={{ width: 48, height: 48, borderRadius: 24, backgroundColor: colors.inverse, opacity: 0.85, transform: [{ translateX: knob.x }, { translateY: knob.y }] }} />
    </View>
  );
}
