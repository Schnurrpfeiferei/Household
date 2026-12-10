// WCAG 2.x contrast between two colours, and the pairs of tokens that must meet it.

import tokens from './tokens.json';

type Scheme = 'light' | 'dark';
type Name = keyof typeof tokens.colors;

const channel = (hex: string, i: number) => {
  const v = parseInt(hex.slice(1 + i * 2, 3 + i * 2), 16) / 255;
  return v <= 0.03928 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4;
};

/** The relative luminance of a `#rrggbb` colour. */
export const luminance = (hex: string) => 0.2126 * channel(hex, 0) + 0.7152 * channel(hex, 1) + 0.0722 * channel(hex, 2);

/** The contrast ratio of two `#rrggbb` colours, from 1 to 21. */
export function contrast(a: string, b: string): number {
  const [hi, lo] = [luminance(a), luminance(b)].sort((x, y) => y - x);
  return (hi + 0.05) / (lo + 0.05);
}

/** Text needs 4.5:1 (WCAG AA), controls and icons that carry meaning 3:1. */
export const TEXT = 4.5;
export const UI = 3;

/** The pairs the design system promises, each with the ratio it needs. */
export function pairs(): { fg: Name; bg: Name; min: number }[] {
  const out: { fg: Name; bg: Name; min: number }[] = [];
  for (const fg of ['ink', 'ink-soft'] as Name[]) for (const bg of ['paper', 'surface', 'sunken'] as Name[]) out.push({ fg, bg, min: TEXT });
  out.push({ fg: 'on-inverse', bg: 'inverse', min: TEXT });
  out.push({ fg: 'danger', bg: 'surface', min: TEXT }, { fg: 'danger', bg: 'paper', min: TEXT });
  for (const bg of ['paper', 'surface'] as Name[]) out.push({ fg: 'control', bg, min: UI }, { fg: 'focus', bg, min: UI });
  const tones = ['recipes', 'cooking', 'money', 'home', 'world', 'space-1', 'space-2', 'space-3', 'space-4', 'space-5', 'space-6'];
  for (const tone of tones) {
    for (const bg of [`${tone}-wash`, 'surface', 'paper']) out.push({ fg: tone as Name, bg: bg as Name, min: TEXT });
  }
  return out;
}

export const colorOf = (name: Name, scheme: Scheme) => tokens.colors[name][scheme];
