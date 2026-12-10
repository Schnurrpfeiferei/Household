// Moving in the world (#159): the stick, the step of the avatar, the follow camera and the creature that trails it.
// Plain numbers, so the rules are tested without a screen.

export interface Vec {
  x: number;
  z: number;
}

/** The stick's direction and strength (0 to 1) for a thumb moved `dx`, `dy` from the centre of a stick of `radius`. */
export function stick(dx: number, dy: number, radius: number): Vec {
  const length = Math.hypot(dx, dy);
  if (length < radius * 0.12) return { x: 0, z: 0 };
  const scale = Math.min(length, radius) / radius / length;
  // Up on the screen is away from the camera, which looks along -z.
  return { x: dx * scale, z: dy * scale };
}

/** Where the avatar is after `dt` seconds of `input`, kept on an island of `radius`, and which way it faces. */
export function step(at: Vec, heading: number, input: Vec, dt: number, speed: number, radius: number): { at: Vec; heading: number; moving: boolean } {
  const strength = Math.hypot(input.x, input.z);
  if (strength === 0) return { at, heading, moving: false };
  let x = at.x + input.x * speed * dt;
  let z = at.z + input.z * speed * dt;
  const out = Math.hypot(x, z);
  if (out > radius) {
    x = (x / out) * radius;
    z = (z / out) * radius;
  }
  return { at: { x, z }, heading: Math.atan2(input.x, input.z), moving: true };
}

/** One frame of something easing towards a target: frame-rate independent. */
export const ease = (from: number, to: number, rate: number, dt: number): number => to + (from - to) * Math.exp(-rate * dt);

/** Where a follower stands: `gap` behind the leader on the line between them, or where it is when close enough. */
export function follow(me: Vec, leader: Vec, gap: number): Vec {
  const dx = me.x - leader.x;
  const dz = me.z - leader.z;
  const d = Math.hypot(dx, dz);
  if (d <= gap) return me;
  return { x: leader.x + (dx / d) * gap, z: leader.z + (dz / d) * gap };
}

/** Rough frames per second over the last frames' durations in seconds. */
export function fps(durations: number[]): number {
  if (durations.length === 0) return 0;
  const total = durations.reduce((a, b) => a + b, 0);
  return total > 0 ? Math.round(durations.length / total) : 0;
}

/** The sky and light for an hour of the day (0 to 24): day, warm morning and evening, blue night. */
export function skyAt(hour: number): { sky: string; ambient: number; sun: number; night: boolean } {
  if (hour >= 7 && hour < 18) return { sky: '#bfe6f5', ambient: 1.6, sun: 1.5, night: false };
  if ((hour >= 5 && hour < 7) || (hour >= 18 && hour < 20)) return { sky: '#f6c9a0', ambient: 1.3, sun: 1.0, night: false };
  return { sky: '#2c3a63', ambient: 0.8, sun: 0.35, night: true };
}

/** The stick a tap-to-walk target gives: full speed towards it, nothing once within `close`. */
export function towards(at: Vec, target: Vec | null, close = 0.25): Vec {
  if (!target) return { x: 0, z: 0 };
  const dx = target.x - at.x;
  const dz = target.z - at.z;
  const d = Math.hypot(dx, dz);
  return d <= close ? { x: 0, z: 0 } : { x: dx / d, z: dz / d };
}
