// The choices of language and region. Port of crates/i18n/src/region.rs.

export const LANGUAGES = [
  { code: 'en', name: 'English' },
  { code: 'de', name: 'Deutsch' },
  { code: 'es', name: 'Español' },
  { code: 'fr', name: 'Français' },
  { code: 'it', name: 'Italiano' },
] as const;

/** The locales dates and numbers can be written for, each named in its own language. */
export const FORMAT_LOCALES: [string, string][] = [
  ['de-DE', 'Deutsch (Deutschland)'],
  ['de-AT', 'Deutsch (Österreich)'],
  ['de-CH', 'Deutsch (Schweiz)'],
  ['en-GB', 'English (United Kingdom)'],
  ['en-IE', 'English (Ireland)'],
  ['en-US', 'English (United States)'],
  ['es-ES', 'Español (España)'],
  ['es-MX', 'Español (México)'],
  ['es-US', 'Español (Estados Unidos)'],
  ['fr-BE', 'Français (Belgique)'],
  ['fr-CA', 'Français (Canada)'],
  ['fr-CH', 'Français (Suisse)'],
  ['fr-FR', 'Français (France)'],
  ['it-CH', 'Italiano (Svizzera)'],
  ['it-IT', 'Italiano (Italia)'],
];

export const CURRENCIES = [
  'EUR', 'USD', 'GBP', 'CHF', 'AUD', 'BRL', 'CAD', 'CNY', 'CZK', 'DKK',
  'HUF', 'INR', 'JPY', 'MXN', 'NOK', 'NZD', 'PLN', 'SEK', 'TRY', 'ZAR',
] as const;

export const WEEKDAYS = [
  'monday', 'tuesday', 'wednesday', 'thursday', 'friday', 'saturday', 'sunday',
] as const;

export const MIN_HANDLE_CHARS = 3;
export const MAX_HANDLE_CHARS = 30;
export const MAX_NAME_CHARS = 100;
export const MAX_PICTURE_BYTES = 5 * 1024 * 1024;
export const MIN_BIRTH_YEAR = 1900;
export const MAX_HOUSEHOLD_NAME_CHARS = 60;

/** The handle as the server stores it, or null if it is not one. */
export function normalizeHandle(handle: string): string | null {
  const h = handle.trim();
  return /^[A-Za-z0-9_]{3,30}$/.test(h) ? h.toLowerCase() : null;
}

/** The image type of a base64 picture, from how it begins. */
export function pictureMime(base64: string): string {
  if (base64.startsWith('iVBOR')) return 'image/png';
  if (base64.startsWith('UklGR')) return 'image/webp';
  return 'image/jpeg';
}

/** Initials of a person's names, for a stand-in picture. */
export function initials(first?: string | null, surname?: string | null, handle?: string | null): string {
  const letters = [first, surname].map((n) => [...(n?.trim() ?? '')][0]).filter(Boolean);
  return (letters.length ? letters.join('') : [...(handle ?? '?')][0]).toUpperCase();
}

/** The two letters shown for someone without a picture: the start of the first name, or of the handle without one. */
export function avatarLetters(first?: string | null, handle?: string | null): string {
  const chars = [...(first?.trim() || handle?.trim() || '?')].slice(0, 2);
  return chars.map((c, i) => (i === 0 ? c.toUpperCase() : c.toLowerCase())).join('');
}

/** How many avatars to draw of `count` people, and how many are left over for a "+N" circle. */
export function avatarSplit(count: number, max = 4): { shown: number; extra: number } {
  if (count <= max) return { shown: count, extra: 0 };
  return { shown: max, extra: count - max };
}
