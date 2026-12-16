// The opening of a chest without WebGL: on a phone until native 3D is measured on a
// device (#160), and on the web when WebGL fails. The chest is drawn from pictures
// rendered from the same 3D models (ChestArt), in front of the same night sky,
// podium and rays as the 3D stage, with the confetti of the burst.

import { useMemo } from 'react';
import { View, useWindowDimensions } from 'react-native';
import Svg, { Circle, Defs, Ellipse, G, LinearGradient, Polygon, RadialGradient, Rect, Stop } from 'react-native-svg';

import { confettiPalette, openingFrame, particleAt, particles } from '../features/chestOpening';
import { ChestArt } from '../ui/CreatureArt';
import type { ChestStageProps } from './stage.types';

function stars(count: number) {
  let a = 17;
  const next = () => {
    a = (a * 16807) % 2147483647;
    return a / 2147483647;
  };
  return Array.from({ length: count }, () => ({ x: next() * 100, y: next() * 55, r: 0.15 + next() * 0.35, o: 0.4 + next() * 0.6 }));
}

export function FlatChestStage({ kind, clock, burst }: ChestStageProps) {
  const { width, height } = useWindowDimensions();
  const c = clock.current;
  const frame = openingFrame(c.t ?? 0, c.rarity);
  const now = Date.now();
  const waiting = c.t === null && !c.still ? { rotation: Math.sin(now / 90) * 4, x: Math.sin(now / 60) * 1.5 } : null;
  const light = frame.tell > 0.05 ? c.color : '#fff1c9';
  const sky = useMemo(() => stars(90), []);
  const pieces = useMemo(() => (burst ? particles(burst.seed, burst.rarity) : []), [burst]);
  const palette = burst ? confettiPalette(burst.rarity, burst.color) : [];
  const view = Math.min(width, height * 0.5, 400);
  const unit = view / 100;
  const turn = c.still ? 0 : (now / 1000) * (c.t === null ? 3 : 3 + 14 * frame.glow);
  return (
    <View pointerEvents="none" style={{ position: 'absolute', top: 0, left: 0, right: 0, bottom: 0 }}>
      {/* The night sky, stars and the horizon glow. */}
      <Svg width="100%" height="100%" viewBox="0 0 100 100" preserveAspectRatio="xMidYMid slice" style={{ position: 'absolute' }}>
        <Defs>
          <LinearGradient id="sky" x1="0" y1="0" x2="0" y2="1">
            <Stop offset="0" stopColor="#0b0a24" />
            <Stop offset="0.62" stopColor="#3d2a63" />
            <Stop offset="0.7" stopColor="#1a1530" />
            <Stop offset="1" stopColor="#120f22" />
          </LinearGradient>
          <RadialGradient id="halo" cx="50%" cy="50%" r="50%">
            <Stop offset="0%" stopColor={light} stopOpacity={0.75} />
            <Stop offset="100%" stopColor={light} stopOpacity={0} />
          </RadialGradient>
        </Defs>
        <Rect x={0} y={0} width={100} height={100} fill="url(#sky)" />
        {sky.map((s, i) => (
          <Circle key={i} cx={s.x} cy={s.y} r={s.r * 0.5} fill="#f4efff" opacity={s.o} />
        ))}
      </Svg>
      <View style={{ position: 'absolute', top: height * 0.12, left: 0, right: 0, height: height * 0.5, alignItems: 'center', justifyContent: 'center' }}>
        <View style={{ width: view, height: view, alignItems: 'center', justifyContent: 'center' }}>
          {/* Rays and the halo behind the chest. */}
          <Svg width={view * 1.6} height={view * 1.6} viewBox="-50 -50 100 100" style={{ position: 'absolute', opacity: c.t === null ? 0.35 : 0.3 + 0.7 * frame.glow }}>
            <G rotation={turn}>
              {Array.from({ length: 12 }, (_, i) => (
                <Polygon key={i} points="-2.5,0 2.5,0 0,-50" fill={light} opacity={0.22} rotation={(i / 12) * 360} origin="0, 0" />
              ))}
            </G>
            <Circle cx={0} cy={0} r={40} fill="url(#halo)" />
          </Svg>
          {/* The podium. */}
          <Svg width={view} height={view * 0.3} viewBox="0 0 100 30" style={{ position: 'absolute', bottom: view * 0.06 }}>
            <Ellipse cx={50} cy={18} rx={46} ry={10} fill="#4a4366" />
            <Ellipse cx={50} cy={14} rx={44} ry={9} fill="#5b5380" stroke={light} strokeOpacity={0.6} strokeWidth={0.8} />
          </Svg>
          {frame.phase !== 'reveal' || frame.creature.scale < 0.15 || c.t === null ? (
            <View
              style={{
                transform: [
                  { translateX: (waiting?.x ?? frame.shake.x) * unit },
                  { translateY: frame.shake.y * unit },
                  { rotate: `${waiting?.rotation ?? frame.shake.rotation}deg` },
                ],
              }}
            >
              <ChestArt kind={kind} lid={c.t === null ? 0 : frame.lid} size={view * 0.8} />
            </View>
          ) : null}
          {burst && frame.phase !== 'charge' ? (
            <Svg width={view} height={view} viewBox="-50 -50 100 100" style={{ position: 'absolute' }}>
              {pieces.map((p, i) => {
                const at = particleAt(p, frame.burstSeconds);
                const fill = palette[p.color % palette.length];
                return p.round ? (
                  <Circle key={i} cx={at.x} cy={at.y - 4} r={p.size} fill={fill} opacity={at.opacity} />
                ) : (
                  <Rect key={i} x={at.x - p.size} y={at.y - 4 - p.size / 2} width={p.size * 2} height={p.size} fill={fill} opacity={at.opacity} rotation={at.rotation} origin={`${at.x}, ${at.y - 4}`} />
                );
              })}
            </Svg>
          ) : null}
        </View>
      </View>
    </View>
  );
}
