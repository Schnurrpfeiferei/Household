import { useEffect, useState } from 'react';
import { AccessibilityInfo, View } from 'react-native';
import Svg, { Path } from 'react-native-svg';

import { MASCOT_VIEW, durationMs, mascotFrame, pathData, type MascotMove, type Paint } from '../mascot';
import { colors } from './kit';

const rgb = (value: number) => `#${value.toString(16).padStart(6, '0')}`;
const paint = (p: Paint | null): string | undefined =>
  p === null ? undefined : p === 'ink-soft' ? colors.muted : rgb(p.rgb);

/** Knolle plays its move once and then holds still. It is decoration, so screen readers skip it. */
export function Mascot({ move, size = 160 }: { move: MascotMove; size?: number }) {
  const [at, setAt] = useState(0);
  const [reduced, setReduced] = useState(false);

  useEffect(() => {
    void AccessibilityInfo.isReduceMotionEnabled().then(setReduced);
  }, []);

  useEffect(() => {
    if (reduced) {
      setAt(durationMs(move));
      return;
    }
    const start = Date.now();
    let frame = 0;
    const tick = () => {
      const elapsed = Math.min(Date.now() - start, durationMs(move));
      setAt(elapsed);
      if (elapsed < durationMs(move)) frame = requestAnimationFrame(tick);
    };
    frame = requestAnimationFrame(tick);
    return () => cancelAnimationFrame(frame);
  }, [move, reduced]);

  const [left, top, width, height] = MASCOT_VIEW;
  return (
    <View accessibilityElementsHidden importantForAccessibility="no-hide-descendants">
      <Svg width={size} height={(size * height) / width} viewBox={`${left} ${top} ${width} ${height}`}>
        {mascotFrame(move, at).map((shape, i) => (
          <Path
            key={i}
            d={pathData(shape.path)}
            fill={paint(shape.fill) ?? 'none'}
            stroke={paint(shape.stroke)}
            strokeWidth={shape.width}
            strokeLinecap="round"
            strokeLinejoin="round"
            opacity={shape.opacity}
          />
        ))}
      </Svg>
    </View>
  );
}
