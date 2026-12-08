// The picture of a boost item: food, a potion or a booster, in the colour of
// its rarity. An item or kind the app does not know shows a plain "?" bottle.

import Svg, { Circle, Path, Rect } from 'react-native-svg';


import { RARITY_COLOR, type Rarity } from '../features/quests';

export function BoostArt({ kind, rarity, size = 64 }: { kind: string; rarity: Rarity; size?: number }) {
  const color = RARITY_COLOR[rarity];
  const ink = '#1d1b18';
  return (
    <Svg width={size} height={size} viewBox="0 0 64 64">
      <Circle cx={32} cy={32} r={29} fill={`${color}33`} />
      {kind === 'food' ? (
        <>
          <Path d="M32 20 C22 14 12 22 14 36 C16 48 26 54 32 50 C38 54 48 48 50 36 C52 22 42 14 32 20 Z" fill="#d9534f" stroke={ink} strokeWidth={2} strokeLinejoin="round" />
          <Path d="M32 20 C32 14 34 11 38 9" stroke="#2f8f3a" strokeWidth={3} fill="none" strokeLinecap="round" />
          <Path d="M36 12 C41 10 45 12 46 16 C41 17 38 16 36 12 Z" fill="#2f8f3a" />
        </>
      ) : kind === 'potion' ? (
        <>
          <Rect x={27} y={10} width={10} height={9} rx={2} fill="#c9b79c" stroke={ink} strokeWidth={2} />
          <Path d="M28 19 L28 27 C16 33 14 52 24 55 L40 55 C50 52 48 33 36 27 L36 19 Z" fill="#fbfaf6" stroke={ink} strokeWidth={2} strokeLinejoin="round" />
          <Path d="M19 42 C22 38 28 45 32 42 C37 39 42 45 46 42 C48 52 44 54 40 54 L24 54 C20 53 18 48 19 42 Z" fill={color} />
        </>
      ) : kind === 'booster' ? (
        <>
          <Rect x={18} y={32} width={28} height={20} rx={5} fill={color} stroke={ink} strokeWidth={2} />
          <Path d="M32 10 L40 24 L32 21 L24 24 Z" fill="#fff6d6" stroke={ink} strokeWidth={2} strokeLinejoin="round" />
          <Path d="M32 28 L32 46 M25 37 L32 30 L39 37" stroke="#fff" strokeWidth={3} fill="none" strokeLinecap="round" strokeLinejoin="round" />
        </>
      ) : (
        <>
          <Path d="M28 14 L36 14 L36 26 C48 32 46 52 38 54 L26 54 C18 52 16 32 28 26 Z" fill="#c9c4d6" stroke={ink} strokeWidth={2} strokeLinejoin="round" />
          <Path d="M28 38 a4 4 0 1 1 6 3 c-2 1 -2 2 -2 4 M32 49 h.01" stroke={ink} strokeWidth={2.4} fill="none" strokeLinecap="round" />
        </>
      )}
    </Svg>
  );
}
