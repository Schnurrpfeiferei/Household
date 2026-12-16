// The timeline of opening a chest, as plain functions of the time since the
// server's answer arrived. The screen draws what a frame says. The higher the
// rarity, the longer the build-up and the bigger the burst: this is where the
// reward is felt.

import type { Rarity } from './quests';

/** How long the chest charges before it bursts, per rarity. */
export const CHARGE_MS: Record<Rarity, number> = { common: 1100, rare: 1400, epic: 1800, legendary: 2400 };
export const BURST_MS = 380;
export const REVEAL_MS = 900;
export const PARTICLES: Record<Rarity, number> = { common: 24, rare: 42, epic: 70, legendary: 130 };

export const totalMs = (rarity: Rarity) => CHARGE_MS[rarity] + BURST_MS + REVEAL_MS;

const clamp = (x: number, lo = 0, hi = 1) => Math.min(hi, Math.max(lo, x));
const easeIn = (p: number) => p * p;
const easeOutBack = (p: number) => {
  const c = 1.9;
  return 1 + (c + 1) * Math.pow(p - 1, 3) + c * Math.pow(p - 1, 2);
};

export type Phase = 'charge' | 'burst' | 'reveal';

export interface Frame {
  phase: Phase;
  /** Offsets of the chest, in view units, and its tilt in degrees. */
  shake: { x: number; y: number; rotation: number };
  /** 0 to 1: the light behind the chest, which takes the colour of the rarity near the end of the charge. */
  glow: number;
  /** How much the glow shows the rarity colour instead of white. */
  tell: number;
  /** 0 to 1: a white flash over the scene at the burst. */
  flash: number;
  /** 0 closed, 1 open. */
  lid: number;
  creature: { scale: number; opacity: number };
  /** 0 to 1: the rarity banner and the buttons fade in. */
  banner: number;
  /** Seconds since the burst, for particles; 0 before it. */
  burstSeconds: number;
}

/** The state of the animation `t` ms after the server answered. */
export function openingFrame(t: number, rarity: Rarity): Frame {
  const charge = CHARGE_MS[rarity];
  const time = Math.max(0, t);
  const p = clamp(time / charge);
  const power = { common: 1, rare: 1.3, epic: 1.7, legendary: 2.2 }[rarity];
  const amplitude = (1 + 11 * easeIn(p)) * power;
  const speed = 0.03 + 0.03 * p;
  const phase: Phase = time < charge ? 'charge' : time < charge + BURST_MS ? 'burst' : 'reveal';
  const afterCharge = Math.max(0, time - charge);
  const burst = clamp(afterCharge / BURST_MS);
  const reveal = clamp((afterCharge - BURST_MS) / REVEAL_MS);
  const calm = phase === 'charge' ? 1 : 0;
  return {
    phase,
    shake: {
      x: Math.sin(time * speed * 2.1) * amplitude * calm,
      y: Math.abs(Math.sin(time * speed * 1.3)) * -amplitude * 0.5 * calm,
      rotation: Math.sin(time * speed) * amplitude * 0.9 * calm,
    },
    glow: phase === 'charge' ? 0.15 + 0.85 * easeIn(p) : 1 - 0.35 * reveal,
    tell: clamp((p - 0.55) / 0.45),
    flash: phase === 'burst' ? 1 - burst : 0,
    lid: phase === 'charge' ? 0 : clamp(burst * 2),
    creature: phase === 'reveal' ? { scale: easeOutBack(reveal), opacity: clamp(reveal * 4) } : { scale: 0, opacity: 0 },
    banner: clamp((reveal - 0.45) / 0.55),
    burstSeconds: phase === 'charge' ? 0 : afterCharge / 1000,
  };
}

export interface Particle {
  vx: number;
  vy: number;
  /** Radians per second. */
  spin: number;
  size: number;
  /** An index into the palette. */
  color: number;
  round: boolean;
}

function stream(seed: number): () => number {
  let a = seed >>> 0;
  return () => {
    a = (a + 0x6d2b79f5) >>> 0;
    let t = a;
    t = Math.imul(t ^ (t >>> 15), t | 1);
    t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}

/** The pieces thrown out of the chest. The same `seed` gives the same burst. */
export function particles(seed: number, rarity: Rarity): Particle[] {
  const next = stream(seed);
  const reach = { common: 38, rare: 46, epic: 56, legendary: 68 }[rarity];
  return Array.from({ length: PARTICLES[rarity] }, () => {
    const angle = -Math.PI / 2 + (next() - 0.5) * Math.PI * 1.7;
    const speed = reach * (0.45 + next() * 0.75);
    return {
      vx: Math.cos(angle) * speed,
      vy: Math.sin(angle) * speed,
      spin: (next() - 0.5) * 14,
      size: 1.2 + next() * 2.2,
      color: Math.floor(next() * 5),
      round: next() < 0.35,
    };
  });
}

/** Where a particle is `seconds` after the burst, in view units from the chest. */
export function particleAt(p: Particle, seconds: number): { x: number; y: number; rotation: number; opacity: number } {
  const gravity = 62;
  return {
    x: p.vx * seconds,
    y: p.vy * seconds + 0.5 * gravity * seconds * seconds,
    rotation: p.spin * seconds * (180 / Math.PI),
    opacity: clamp(1.6 - seconds * 0.55),
  };
}

/** Confetti colours: the rarity first, then a bright mix. */
export function confettiPalette(rarity: Rarity, base: string): string[] {
  const mix = ['#ff5d8f', '#ffd23f', '#3bceac', '#4cc9f0'];
  return rarity === 'legendary' ? [base, '#ffd23f', '#ff5d8f', '#fff3b0', '#4cc9f0'] : [base, ...mix];
}

/** Where the lid of the 3D chests starts to swing up in their "Open" clip, in seconds. */
export const OPEN_CLIP_POP = 1.4;

/**
 * Where to hold the 3D chest's "Open" clip `t` ms after the server answered: its wind-up is
 * stretched over the charge of the rarity, so the lid pops exactly at the burst, and after
 * that the clip runs in real time. Past `duration` the chest rests open (the OpenIdle clip).
 */
export function openClipTime(t: number, rarity: Rarity, duration: number): { time: number; done: boolean } {
  const charge = CHARGE_MS[rarity];
  const time = Math.max(0, t);
  if (time < charge) return { time: (time / charge) * OPEN_CLIP_POP, done: false };
  const after = OPEN_CLIP_POP + (time - charge) / 1000;
  return after >= duration ? { time: duration, done: true } : { time: after, done: false };
}
