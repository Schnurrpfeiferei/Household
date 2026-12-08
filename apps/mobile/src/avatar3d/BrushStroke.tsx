// One dab of paint, pulled from left to right: uneven edges and a slightly
// ragged end. The shape follows from the seed, so a colour keeps its stroke.

import Svg, { Path } from 'react-native-svg';

/** Numbers from 0 to 1 that repeat for the same seed. */
function dice(seed: number): () => number {
  let state = (seed * 2654435761) % 2147483647 || 1;
  return () => {
    state = (state * 48271) % 2147483647;
    return state / 2147483647;
  };
}

type Point = [number, number];

/** A soft line through the points: each bends the curve, the halfway marks carry it. */
const through = (points: Point[]) =>
  points
    .slice(1, -1)
    .map(([x, y], i) => {
      const [nx, ny] = points[i + 2];
      return `Q${x} ${y} ${(x + nx) / 2} ${(y + ny) / 2}`;
    })
    .join(' ') + ` L${points[points.length - 1].join(' ')}`;

function shapes(seed: number) {
  const roll = dice(seed + 1);
  for (let i = 0; i < 5; i++) roll(); // The first rolls of small seeds look alike.
  const wobble = (by: number) => (roll() - 0.5) * 2 * by;
  const slope = wobble(3);
  const at = (x: number, y: number): Point => [+x.toFixed(1), +(y + (slope * (x - 32)) / 30).toFixed(1)];

  // Along the top to the right, round a slightly wavy end, then back along the bottom.
  const top = [7, 18, 30, 42, 54].map((x) => at(x + wobble(2), 9 + wobble(3)));
  const end = [at(61 + wobble(2), 12 + wobble(1)), at(54 + wobble(2), 16.5 + wobble(1.5)), at(59 + wobble(2), 20 + wobble(1))];
  const bottom = [54, 42, 30, 18, 7].map((x) => at(x + wobble(2), 23 + wobble(3)));
  const body = `M${top[0].join(' ')} ${through(top)} ${through([top[top.length - 1], ...end, bottom[0]])} ${through(bottom)} Q${at(wobble(2.5), 16 + wobble(4)).join(' ')} ${top[0].join(' ')} Z`;

  const underline = `M${at(8 + wobble(3), 30 + wobble(1)).join(' ')} Q${at(30 + wobble(6), 28 + wobble(2)).join(' ')} ${at(52 + wobble(4), 30 + wobble(1.5)).join(' ')}`;
  return { body, underline };
}

export function BrushStroke({ color, edge, ink, seed, selected }: { color: string; edge: string; ink: string; seed: number; selected: boolean }) {
  const { body, underline } = shapes(seed);
  return (
    <Svg width={40} height={36} viewBox="0 0 64 36" preserveAspectRatio="none">
      {/* A faint rim, so that pale paint still shows on the paper. */}
      <Path d={body} fill={color} stroke={edge} strokeWidth={0.8} strokeLinejoin="round" />
      {selected ? <Path d={underline} stroke={ink} strokeWidth={2.4} strokeLinecap="round" fill="none" /> : null}
    </Svg>
  );
}
