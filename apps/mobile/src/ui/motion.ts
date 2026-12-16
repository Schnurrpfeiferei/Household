// Motion rules of the design system: short, and none at all when the person
// asked the system to reduce motion. Every animation that moves something
// asks `useReducedMotion` and uses `duration`, which is 0 when reduced.

import { useEffect, useRef, useState } from 'react';
import { AccessibilityInfo, Animated, Easing } from 'react-native';

import tokens from './tokens.json';

/** How long each kind of movement takes, in milliseconds. */
export const motion = {
  press: tokens.motion['press-ms'],
  sheet: tokens.motion['sheet-ms'],
  tab: tokens.motion['tab-ms'],
  tick: tokens.motion['tick-ms'],
  toast: tokens.motion['toast-ms'],
};

/** The duration to use: none when motion is reduced. */
export const duration = (ms: number, reduced: boolean) => (reduced ? 0 : ms);

/** Whether the system asks for reduced motion; follows changes while the app runs. */
export function useReducedMotion(): boolean {
  const [reduced, setReduced] = useState(false);
  useEffect(() => {
    let live = true;
    AccessibilityInfo.isReduceMotionEnabled()
      .then((r) => live && setReduced(r))
      .catch(() => undefined);
    const sub = AccessibilityInfo.addEventListener('reduceMotionChanged', setReduced);
    return () => {
      live = false;
      sub.remove();
    };
  }, []);
  return reduced;
}

/** The design system's curve, cubic-bezier(.2,.8,.2,1): quick start, soft landing. */
export const ease = Easing.bezier(...(tokens.motion.easing as [number, number, number, number]));

/**
 * Keeps something mounted while it animates out. `progress` runs from 0 (gone) to 1 (shown):
 * in with a soft spring, out with a short timing; `mounted` turns false once it is gone.
 */
export function usePresence(visible: boolean, reduced: boolean, ms: number = motion.sheet): { mounted: boolean; progress: Animated.Value } {
  const progress = useRef(new Animated.Value(visible ? 1 : 0)).current;
  const [mounted, setMounted] = useState(visible);
  useEffect(() => {
    if (visible) {
      setMounted(true);
      if (reduced) return progress.setValue(1);
      Animated.spring(progress, { toValue: 1, useNativeDriver: true, damping: 22, stiffness: 240, mass: 0.9, overshootClamping: false }).start();
    } else {
      if (reduced) {
        progress.setValue(0);
        return setMounted(false);
      }
      Animated.timing(progress, { toValue: 0, duration: ms * 0.75, easing: ease, useNativeDriver: true }).start(({ finished }) => finished && setMounted(false));
    }
  }, [visible, reduced, ms, progress]);
  return { mounted, progress };
}

/** How a screen comes into view: pushed onto a stack, popped back to, or a tab switched to. */
export type Enter = 'push' | 'pop' | 'tab' | 'none';

/**
 * The entrance of a screen each time it becomes visible: a push slides in from the right, a
 * pop from the left, a tab fades and rises a little. Returns the style for an Animated.View.
 */
export function useEnter(visible: boolean, enter: Enter, reduced: boolean) {
  const animate = visible && enter !== 'none' && !reduced;
  const t = useRef(new Animated.Value(animate ? 0 : 1)).current;
  // Which entrance is running is decided while drawing, when the screen turns visible.
  const from = useRef<Enter>(visible ? enter : 'none');
  const was = useRef(visible);
  if (visible && !was.current) from.current = enter;
  was.current = visible;
  useEffect(() => {
    if (!visible || reduced || from.current === 'none') return;
    t.setValue(0);
    Animated.timing(t, { toValue: 1, duration: from.current === 'tab' ? motion.tab : motion.sheet + 40, easing: ease, useNativeDriver: true }).start();
  }, [visible]); // eslint-disable-line react-hooks/exhaustive-deps
  const dx = from.current === 'push' ? 48 : from.current === 'pop' ? -32 : 0;
  const dy = from.current === 'tab' ? 10 : 0;
  return {
    opacity: t.interpolate({ inputRange: [0, 1], outputRange: [from.current === 'tab' ? 0 : 0.4, 1] }),
    transform: [{ translateX: t.interpolate({ inputRange: [0, 1], outputRange: [dx, 0] }) }, { translateY: t.interpolate({ inputRange: [0, 1], outputRange: [dy, 0] }) }],
  };
}
