// Small helpers of the first start (#158).
import { householdToken } from '../links';
import { normalizeHandle } from '../region';

/** A handle suggested from a first name: lower case letters and digits, or empty. */
export const suggestHandle = (first: string): string => normalizeHandle(first.normalize('NFD').replace(/[̀-ͯ]/g, '').replace(/[^A-Za-z0-9_]/g, '')) ?? '';

/** The invite in what was pasted: a whole invite link, or the code alone. */
export const inviteOf = (text: string): string | null => {
  const trimmed = text.trim();
  if (!trimmed) return null;
  return householdToken(trimmed) ?? (/^[A-Za-z0-9_-]{8,}$/.test(trimmed) ? trimmed : null);
};
