// Draws an avatar from its base look and what it wears. Decoration with a
// text label for screen readers; it never moves, so "reduce motion" has
// nothing to switch off.

import Svg, { Circle, Path } from 'react-native-svg';

import { AVATAR_VIEW, DEFAULT_LOOK, avatarParts, type AvatarLook, type Part, type Worn } from '../features/avatar';

function Piece({ part }: { part: Part }) {
  const common = { fill: part.fill ?? 'none', stroke: part.stroke, strokeWidth: part.width || undefined, strokeLinecap: 'round' as const, strokeLinejoin: 'round' as const };
  return part.kind === 'circle' ? <Circle cx={part.cx} cy={part.cy} r={part.r} {...common} /> : <Path d={part.d} {...common} />;
}

/** `size` is the width; the figure is a little taller than wide. */
export function AvatarFigure({ look = DEFAULT_LOOK, worn = [], size = 120, label }: { look?: AvatarLook; worn?: Worn[]; size?: number; label?: string }) {
  return (
    <Svg
      width={size}
      height={(size * AVATAR_VIEW.height) / AVATAR_VIEW.width}
      viewBox={`0 0 ${AVATAR_VIEW.width} ${AVATAR_VIEW.height}`}
      accessibilityLabel={label}
      accessible={!!label}
      accessibilityRole={label ? 'image' : undefined}
    >
      {avatarParts(look, worn).map((part, i) => (
        <Piece key={i} part={part} />
      ))}
    </Svg>
  );
}
