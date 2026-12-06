// Knolle, the mascot: the drawing and timing of its "hello" and "all done"
// moves. Port of crates/core/src/mascot.rs. A view asks for the frame at a time
// and fills and strokes the paths it gets.
//
// Each move plays once, in less than five seconds, and then holds still. With
// reduced motion set, a view draws the still pose only. The mascot is
// decoration: screen readers skip it.

/** The part of the drawing every frame fits in: left, top, width, height. */
export const MASCOT_VIEW = [-6, 0, 212, 186] as const;

export type MascotMove = 'hello' | 'done';

export const durationMs = (move: MascotMove): number => (move === 'hello' ? 2200 : 1600);

export type Segment =
  | { kind: 'move'; x: number; y: number }
  | { kind: 'line'; x: number; y: number }
  | { kind: 'curve'; x1: number; y1: number; x2: number; y2: number; x: number; y: number }
  | { kind: 'close' };

/** A colour of the mascot's own, or the theme's soft ink. */
export type Paint = { rgb: number } | 'ink-soft';

export interface Shape {
  path: Segment[];
  fill: Paint | null;
  stroke: Paint | null;
  width: number;
  opacity: number;
}

const SKIN: Paint = { rgb: 0xdcae68 };
const SHADE: Paint = { rgb: 0xb5813f };
const FACE: Paint = { rgb: 0x1d1b18 };
const BLUSH: Paint = { rgb: 0xe4735a };

const BODY =
  'M106 49C137 50 160 75 161 108C163 145 137 170 102 169C67 171 39 151 39 121C39 102 49 94 52 80C60 59 80 48 106 49Z';
const DIMPLES = 'M128 72q7-5 13 2M144 144q7-2 9-9M52 142q2 7 9 9M72 76q4-5 10-4';
const EYES = ['M69 107q7-10 14 0', 'M113 107q7-10 14 0'];
const MOUTH = 'M88 117q10 20 20 0Z';
const ARM_LEFT = 'M44 124Q16 118 18 96';
const ARM_RIGHT = 'M156 124Q184 118 182 96';

interface Pose {
  x: number;
  y: number;
  degrees: number;
  scaleX: number;
  scaleY: number;
}

const REST: Pose = { x: 0, y: 0, degrees: 0, scaleX: 1, scaleY: 1 };
const turned = (degrees: number): Pose => ({ ...REST, degrees });
const scaled = (scaleX: number, scaleY: number): Pose => ({ ...REST, scaleX, scaleY });
const jumped = (y: number, scaleX: number, scaleY: number): Pose => ({ ...scaled(scaleX, scaleY), y });

/** Keyframes as [offset from 0 to 1, pose, opacity]. */
type Track = [number, Pose, number][];

const mix = (a: number, b: number, t: number) => a + (b - a) * t;

/** The pose and opacity of a track at `progress`. */
export function sample(track: Track, progress: number): [Pose, number] {
  let to = track.findIndex(([offset]) => offset >= progress);
  if (to < 0) to = Math.max(0, track.length - 1);
  const target = track[to];
  if (!target) return [REST, 1];
  const [toAt, b, bOpacity] = target;
  const [fromAt, a, aOpacity] = track[Math.max(0, to - 1)];
  const span = toAt - fromAt;
  const t = span > 0 ? Math.min(1, Math.max(0, (progress - fromAt) / span)) : 1;
  return [
    {
      x: mix(a.x, b.x, t),
      y: mix(a.y, b.y, t),
      degrees: mix(a.degrees, b.degrees, t),
      scaleX: mix(a.scaleX, b.scaleX, t),
      scaleY: mix(a.scaleY, b.scaleY, t),
    },
    mix(aOpacity, bOpacity, t),
  ];
}

/** Keyframes evenly spread over the move. */
const even = (poses: Pose[]): Track =>
  poses.map((pose, i) => [i / (Math.max(poses.length, 2) - 1), pose, 1]);

/** The CSS `ease-in-out` curve, `cubic-bezier(.42, 0, .58, 1)`. */
export function easeInOut(x: number): number {
  const at = (p1: number, p2: number, t: number) => {
    const u = 1 - t;
    return 3 * u * u * t * p1 + 3 * u * t * t * p2 + t * t * t;
  };
  // The horizontal curve only rises, so halving finds its parameter.
  let low = 0;
  let high = 1;
  for (let i = 0; i < 24; i++) {
    const middle = (low + high) / 2;
    if (at(0.42, 0.58, middle) < x) low = middle;
    else high = middle;
  }
  return at(0, 1, (low + high) / 2);
}

/** Reads the path commands the drawing uses: M, C, Q, q, h, v and Z. */
export function parse(data: string): Segment[] {
  const path: Segment[] = [];
  let x = 0;
  let y = 0;
  for (const [, command, args] of data.matchAll(/([A-Za-z])([^A-Za-z]*)/g)) {
    // A minus sign also separates numbers.
    const n = args
      .replace(/-/g, ' -')
      .split(/[\s,]+/)
      .filter(Boolean)
      .map(Number);
    if (command === 'M' && n.length === 2) {
      [x, y] = n;
      path.push({ kind: 'move', x, y });
    } else if (command === 'C') {
      for (let i = 0; i + 6 <= n.length; i += 6) {
        const [x1, y1, x2, y2, tx, ty] = n.slice(i, i + 6);
        [x, y] = [tx, ty];
        path.push({ kind: 'curve', x1, y1, x2, y2, x, y });
      }
    } else if ((command === 'Q' || command === 'q') && n.length === 4) {
      const [dx, dy] = command === 'q' ? [x, y] : [0, 0];
      const [cx, cy, tx, ty] = [n[0] + dx, n[1] + dy, n[2] + dx, n[3] + dy];
      const twoThirds = (from: number, control: number) => from + ((control - from) * 2) / 3;
      path.push({
        kind: 'curve',
        x1: twoThirds(x, cx),
        y1: twoThirds(y, cy),
        x2: twoThirds(tx, cx),
        y2: twoThirds(ty, cy),
        x: tx,
        y: ty,
      });
      [x, y] = [tx, ty];
    } else if (command === 'h' && n.length === 1) {
      x += n[0];
      path.push({ kind: 'line', x, y });
    } else if (command === 'v' && n.length === 1) {
      y += n[0];
      path.push({ kind: 'line', x, y });
    } else if (command === 'Z') {
      path.push({ kind: 'close' });
    }
  }
  return path;
}

function ellipse(x: number, y: number, rx: number, ry: number): Segment[] {
  // How far a curve's controls reach to follow a quarter circle.
  const reach = 0.5522848;
  const [kx, ky] = [rx * reach, ry * reach];
  const curve = (x1: number, y1: number, x2: number, y2: number, ex: number, ey: number): Segment => ({
    kind: 'curve',
    x1,
    y1,
    x2,
    y2,
    x: ex,
    y: ey,
  });
  return [
    { kind: 'move', x: x + rx, y },
    curve(x + rx, y + ky, x + kx, y + ry, x, y + ry),
    curve(x - kx, y + ry, x - rx, y + ky, x - rx, y),
    curve(x - rx, y - ky, x - kx, y - ry, x, y - ry),
    curve(x + kx, y - ry, x + rx, y - ky, x + rx, y),
    { kind: 'close' },
  ];
}

const filled = (path: Segment[], paint: Paint): Shape => ({ path, fill: paint, stroke: null, width: 0, opacity: 1 });
const stroked = (path: Segment[], paint: Paint, width: number): Shape => ({
  path,
  fill: null,
  stroke: paint,
  width,
  opacity: 1,
});

/** Moves a shape into a pose about `origin`. */
function place(shape: Shape, pose: Pose, origin: [number, number]): void {
  const rad = (pose.degrees * Math.PI) / 180;
  const [sin, cos] = [Math.sin(rad), Math.cos(rad)];
  const point = (px: number, py: number): [number, number] => {
    const dx = (px - origin[0]) * pose.scaleX;
    const dy = (py - origin[1]) * pose.scaleY;
    return [origin[0] + dx * cos - dy * sin + pose.x, origin[1] + dx * sin + dy * cos + pose.y];
  };
  shape.path = shape.path.map((s): Segment => {
    if (s.kind === 'move' || s.kind === 'line') {
      const [x, y] = point(s.x, s.y);
      return { ...s, x, y };
    }
    if (s.kind === 'curve') {
      const [x1, y1] = point(s.x1, s.y1);
      const [x2, y2] = point(s.x2, s.y2);
      const [x, y] = point(s.x, s.y);
      return { kind: 'curve', x1, y1, x2, y2, x, y };
    }
    return s;
  });
  // Lines grow and shrink with what they are part of.
  shape.width *= Math.sqrt(Math.abs(pose.scaleX) * Math.abs(pose.scaleY));
}

/** The shapes of a move, `atMs` after it began. Later times give the pose that is held. */
export function mascotFrame(move: MascotMove, atMs: number): Shape[] {
  const progress = Math.min(atMs / durationMs(move), 1);
  const t = easeInOut(progress);
  const pose = (track: Track) => sample(track, t)[0];

  let all: Pose;
  let shadow: Pose;
  let armLeft: Pose | null;
  let armRight: Pose;
  if (move === 'hello') {
    all = pose(even([REST, turned(-6), turned(-5), turned(-6), REST]));
    shadow = REST;
    armLeft = null;
    armRight = pose(even([50, -24, 16, -24, 16, 0].map(turned)));
  } else {
    all = pose([
      [0, REST, 1],
      [0.14, scaled(1.12, 0.84), 1],
      [0.34, jumped(-28, 0.93, 1.08), 1],
      [0.52, jumped(-25.2, 1, 1), 1],
      [0.66, scaled(1.13, 0.83), 1],
      [0.8, jumped(-5, 0.97, 1.04), 1],
      [1, REST, 1],
    ]);
    shadow = pose(even([1, 1.1, 0.6, 1.15, 1].map((s) => scaled(s, s))));
    armLeft = pose(even([0, -30, 40, -10, 0].map(turned)));
    armRight = pose(even([0, 30, -40, 10, 0].map(turned)));
  }

  const ground: Shape = { ...filled(ellipse(100, 176, 66, 6), FACE), opacity: 0.12 };
  place(ground, shadow, [100, 176]);

  const body: Shape[] = [
    filled(ellipse(76, 170, 15, 8), SHADE),
    filled(ellipse(126, 170, 15, 8), SHADE),
    filled(parse(BODY), SKIN),
    stroked(parse(DIMPLES), SHADE, 3.5),
  ];
  for (const [x, y, r] of [
    [135, 76, 2],
    [147, 138, 2],
    [58, 142, 2],
    [112, 155, 2.5],
    [84, 63, 1.8],
  ]) {
    body.push(filled(ellipse(x, y, r, r), SHADE));
  }
  body.push(...EYES.map((eye) => stroked(parse(eye), FACE, 4)));
  for (const x of [62, 134]) body.push({ ...filled(ellipse(x, 119, 8, 4.5), BLUSH), opacity: 0.55 });
  body.push({ ...filled(parse(MOUTH), FACE), stroke: FACE, width: 4 });
  const arms: [string, Pose, [number, number]][] = [];
  if (armLeft) arms.push([ARM_LEFT, armLeft, [40, 122]]);
  arms.push([ARM_RIGHT, armRight, [160, 122]]);
  for (const [data, p, origin] of arms) {
    const arm = stroked(parse(data), SHADE, 12);
    place(arm, p, origin);
    body.push(arm);
  }
  for (const shape of body) place(shape, all, [100, 170]);

  const sparks: [number, number][] =
    move === 'hello'
      ? [[34, 56]]
      : [
          [22, 54],
          [178, 34],
          [186, 120],
        ];
  const shapes = [ground, ...body];
  sparks.forEach(([x, y], index) => {
    const delay = index * 0.1;
    const size = (s: number, degrees: number): Pose => ({ ...scaled(s, s), degrees });
    const [p, opacity] = sample(
      [
        [0, size(0.2, 0), 0],
        [0.2 + delay, size(0.3, 0), 0],
        [0.45 + delay, size(1.2, 45), 1],
        [1, size(0.8, 90), 0],
      ],
      t,
    );
    if (opacity <= 0) return;
    const data = `M${x} ${y - 10}v7M${x} ${y + 3}v7M${x - 10} ${y}h7M${x + 3} ${y}h7`;
    const spark: Shape = { ...stroked(parse(data), 'ink-soft', 3.5), opacity };
    place(spark, p, [x, y]);
    shapes.push(spark);
  });
  return shapes;
}

/** An SVG path string for a shape's segments. */
export function pathData(path: Segment[]): string {
  return path
    .map((s) => {
      switch (s.kind) {
        case 'move':
          return `M${s.x} ${s.y}`;
        case 'line':
          return `L${s.x} ${s.y}`;
        case 'curve':
          return `C${s.x1} ${s.y1} ${s.x2} ${s.y2} ${s.x} ${s.y}`;
        default:
          return 'Z';
      }
    })
    .join('');
}
