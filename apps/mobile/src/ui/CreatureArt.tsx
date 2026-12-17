import { Image, View } from 'react-native';
import Svg, { Circle, Defs, Ellipse, G, Path, RadialGradient, Rect, Stop } from 'react-native-svg';

import { CHEST_SPRITES } from '../avatar3d/chests.generated';
import { CREATURE_SPRITES } from '../creatures3d/sprites.generated';
import { RARITY_COLOR, chestColors, creatureLook, hsl, type Look, type Rarity } from '../features/quests';

const SHAPES = {
  round: { rx: 30, ry: 28 },
  tall: { rx: 24, ry: 34 },
  wide: { rx: 35, ry: 24 },
} as const;

/**
 * A creature: the picture of its 3D model (#306), or drawn from its key while it has none. `silhouette`
 * is how an undiscovered one shows.
 */
export function CreatureArt({ species, rarity, size = 120, silhouette }: { species: string; rarity: Rarity; size?: number; silhouette?: boolean }) {
  const look = creatureLook(species, rarity);
  const sprite = CREATURE_SPRITES[species];
  if (sprite) {
    const aura = !silhouette && (rarity === 'epic' || rarity === 'legendary');
    return (
      <View style={{ width: size, height: size }}>
        {aura ? (
          <Svg width={size} height={size} viewBox="0 0 100 100" style={{ position: 'absolute' }}>
            <Aura rarity={rarity} />
          </Svg>
        ) : null}
        <Image source={sprite} style={{ width: size, height: size, tintColor: silhouette ? '#2b2b30' : undefined }} resizeMode="contain" />
      </View>
    );
  }
  return (
    <Svg width={size} height={size} viewBox="0 0 100 100">
      <Figure look={look} silhouette={!!silhouette} />
    </Svg>
  );
}

/** The glow behind an epic or legendary creature, in its rarity's colour. */
function Aura({ rarity }: { rarity: Rarity }) {
  const aura = RARITY_COLOR[rarity];
  return (
    <>
      <Defs>
        <RadialGradient id={`aura-${rarity}`} cx="50%" cy="50%" r="50%">
          <Stop offset="55%" stopColor={aura} stopOpacity={0.5} />
          <Stop offset="100%" stopColor={aura} stopOpacity={0} />
        </RadialGradient>
      </Defs>
      <Circle cx={50} cy={56} r={48} fill={`url(#aura-${rarity})`} />
    </>
  );
}

function Figure({ look, silhouette }: { look: Look; silhouette: boolean }) {
  const { rx, ry } = SHAPES[look.shape];
  const cx = 50;
  const cy = 94 - ry;
  const ink = silhouette ? '#2b2b30' : undefined;
  const body = ink ?? hsl(look.hue, 62, 62);
  const dark = ink ?? hsl(look.hue, 55, 42);
  const light = ink ?? hsl(look.hue, 70, 84);
  const accent = ink ?? hsl(look.accent, 75, 62);
  const top = cy - ry;
  return (
    <G>
      {!silhouette && (look.rarity === 'epic' || look.rarity === 'legendary') ? <Aura rarity={look.rarity} /> : null}
      {look.tail ? <Path d={`M${cx + rx - 6} ${cy + 6} q 26 -4 20 -26 q -8 12 -22 12 z`} fill={dark} /> : null}
      {look.wings ? (
        <>
          <Path d={`M${cx - rx + 4} ${cy - 4} q -30 -22 -22 -32 q 22 4 26 22 z`} fill={accent} />
          <Path d={`M${cx + rx - 4} ${cy - 4} q 30 -22 22 -32 q -22 4 -26 22 z`} fill={accent} />
        </>
      ) : null}
      {look.ears === 'cat' ? (
        <>
          <Path d={`M${cx - rx * 0.75} ${top + 8} l 2 -20 l 15 12 z`} fill={dark} />
          <Path d={`M${cx + rx * 0.75} ${top + 8} l -2 -20 l -15 12 z`} fill={dark} />
        </>
      ) : null}
      {look.ears === 'round' ? (
        <>
          <Circle cx={cx - rx * 0.6} cy={top + 3} r={8} fill={dark} />
          <Circle cx={cx + rx * 0.6} cy={top + 3} r={8} fill={dark} />
        </>
      ) : null}
      {look.ears === 'horns' ? (
        <>
          <Path d={`M${cx - 14} ${top + 5} q -4 -16 -12 -18 q 4 18 12 22 z`} fill={ink ?? '#f1e6c8'} />
          <Path d={`M${cx + 14} ${top + 5} q 4 -16 12 -18 q -4 18 -12 22 z`} fill={ink ?? '#f1e6c8'} />
        </>
      ) : null}
      {look.ears === 'antenna' ? (
        <>
          <Path d={`M${cx} ${top + 4} q 0 -12 8 -16`} stroke={dark} strokeWidth={3} fill="none" strokeLinecap="round" />
          <Circle cx={cx + 9} cy={top - 13} r={4.5} fill={accent} />
        </>
      ) : null}
      <Ellipse cx={cx} cy={cy} rx={rx} ry={ry} fill={body} />
      {silhouette ? null : (
        <>
          <Ellipse cx={cx} cy={cy + ry * 0.35} rx={rx * 0.62} ry={ry * 0.5} fill={light} />
          {look.spots ? (
            <>
              <Circle cx={cx - rx * 0.55} cy={cy - ry * 0.1} r={4} fill={accent} opacity={0.8} />
              <Circle cx={cx + rx * 0.5} cy={cy - ry * 0.35} r={3} fill={accent} opacity={0.8} />
              <Circle cx={cx + rx * 0.2} cy={cy - ry * 0.7} r={2.4} fill={accent} opacity={0.8} />
            </>
          ) : null}
          <Eyes look={look} cx={cx} y={cy - ry * 0.25} />
          <Path d={`M${cx - 5} ${cy + 2} q 5 5 10 0`} stroke="#3a2a26" strokeWidth={2} fill="none" strokeLinecap="round" />
          <Circle cx={cx - rx * 0.62} cy={cy + 2} r={4} fill="#ff8fa3" opacity={0.55} />
          <Circle cx={cx + rx * 0.62} cy={cy + 2} r={4} fill="#ff8fa3" opacity={0.55} />
          {look.rarity === 'epic' || look.rarity === 'legendary' ? (
            <Path d={`M${cx} ${top + 7} l 4 5 l -4 6 l -4 -6 z`} fill={RARITY_COLOR[look.rarity]} stroke="#fff" strokeWidth={1} />
          ) : null}
          {look.rarity === 'legendary' ? (
            <Path
              d={`M${cx - 15} ${top - 1} l 4 -13 l 6 8 l 5 -11 l 5 11 l 6 -8 l 4 13 z`}
              fill="#f7b500"
              stroke="#a86f00"
              strokeWidth={1.2}
              strokeLinejoin="round"
            />
          ) : null}
          {look.rarity !== 'common' ? <Sparkle x={cx + rx + 6} y={top + 4} /> : null}
        </>
      )}
    </G>
  );
}

function Eyes({ look, cx, y }: { look: Look; cx: number; y: number }) {
  const dx = 11;
  if (look.eyes === 'sleepy') {
    return (
      <>
        <Path d={`M${cx - dx - 5} ${y} q 5 5 10 0`} stroke="#2b1d1a" strokeWidth={2.4} fill="none" strokeLinecap="round" />
        <Path d={`M${cx + dx - 5} ${y} q 5 5 10 0`} stroke="#2b1d1a" strokeWidth={2.4} fill="none" strokeLinecap="round" />
      </>
    );
  }
  const r = look.eyes === 'big' ? 6.5 : 3.6;
  return (
    <>
      <Circle cx={cx - dx} cy={y} r={r} fill="#2b1d1a" />
      <Circle cx={cx + dx} cy={y} r={r} fill="#2b1d1a" />
      <Circle cx={cx - dx + r * 0.35} cy={y - r * 0.35} r={r * 0.34} fill="#fff" />
      <Circle cx={cx + dx + r * 0.35} cy={y - r * 0.35} r={r * 0.34} fill="#fff" />
    </>
  );
}

function Sparkle({ x, y }: { x: number; y: number }) {
  return <Path d={`M${x} ${y - 7} l 2 5 l 5 2 l -5 2 l -2 5 l -2 -5 l -5 -2 l 5 -2 z`} fill="#fff" opacity={0.95} />;
}

/** A chest, shut or open (`lid` from 0 to 1): the 3D model's picture, or a drawn one for a kind it has none for. */
export function ChestArt({ kind, lid = 0, size = 160 }: { kind: string; lid?: number; size?: number }) {
  const frames = CHEST_SPRITES[kind];
  if (frames) {
    const frame = Math.min(frames.length - 1, Math.max(0, Math.round(lid * (frames.length - 1))));
    return <Image source={frames[frame]} style={{ width: size, height: size }} resizeMode="contain" />;
  }
  const { body, trim } = chestColors(kind);
  return (
    <Svg width={size} height={size} viewBox="0 0 100 100">
      <Ellipse cx={50} cy={88} rx={36} ry={5} fill="#000" opacity={0.18} />
      <Rect x={14} y={48} width={72} height={38} rx={5} fill={body} stroke={trim} strokeWidth={2.5} />
      <Rect x={14} y={58} width={72} height={5} fill={trim} opacity={0.55} />
      {lid > 0.05 ? <Rect x={20} y={52} width={60} height={6} fill="#ffe9a6" opacity={Math.min(1, lid)} /> : null}
      <G rotation={-lid * 72} origin="16, 48">
        <Path d="M14 48 v-12 q0 -14 36 -14 q36 0 36 14 v12 z" fill={body} stroke={trim} strokeWidth={2.5} strokeLinejoin="round" />
        <Rect x={14} y={42} width={72} height={5} fill={trim} opacity={0.55} />
      </G>
      <Rect x={44} y={52} width={12} height={14} rx={2.5} fill={trim} />
      <Circle cx={50} cy={59} r={2.2} fill="#ffe9a6" />
      {kind === 'boost' ? <Path d="M50 67 L52.5 73 L59 73.5 L54 78 L55.5 84 L50 80.8 L44.5 84 L46 78 L41 73.5 L47.5 73 Z" fill="#ffe9a6" stroke={trim} strokeWidth={1} strokeLinejoin="round" /> : null}
      {kind === 'clothing' ? <Path d="M40 72 L45 70 Q50 74 55 70 L60 72 L58 77 L55 76 L55 83 L45 83 L45 76 L42 77 Z" fill="#ffe9a6" stroke={trim} strokeWidth={1} strokeLinejoin="round" /> : null}
    </Svg>
  );
}
