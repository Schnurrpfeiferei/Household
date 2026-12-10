// Motion rules of the design system: short, and none at all when the person
// asked the system to reduce motion. Every animation that moves something
// asks `useReducedMotion` and uses `duration`, which is 0 when reduced.

import { useEffect, useState } from 'react';
import { AccessibilityInfo } from 'react-native';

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
