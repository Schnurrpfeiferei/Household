import { describe, expect, it } from 'vitest';

import { avatarLetters, avatarSplit, initials, normalizeHandle, pictureMime } from './region';

describe('handles', () => {
  it('turns capitals into small letters, and refuses what the server refuses', () => {
    expect(normalizeHandle('  Anna_K ')).toBe('anna_k');
    expect(normalizeHandle('ab')).toBeNull();
    expect(normalizeHandle('a b c')).toBeNull();
    expect(normalizeHandle('x'.repeat(31))).toBeNull();
  });
});

describe('pictures and initials', () => {
  it('knows the type of a picture from its first bytes', () => {
    expect(pictureMime('iVBORw0KGgo=')).toBe('image/png');
    expect(pictureMime('UklGRg==')).toBe('image/webp');
    expect(pictureMime('/9j/4AAQ')).toBe('image/jpeg');
  });

  it('shows the initials of the names, or of the handle without them', () => {
    expect(initials('anna', 'Kraus', 'ak')).toBe('AK');
    expect(initials(null, null, 'zed')).toBe('Z');
  });
});

describe('avatars', () => {
  it('shows the first two letters of the first name, or of the handle without one', () => {
    expect(avatarLetters('johanna', 'jo_k')).toBe('Jo');
    expect(avatarLetters(' Ada ', null)).toBe('Ad');
    expect(avatarLetters('Å', null)).toBe('Å');
    expect(avatarLetters(null, 'zed')).toBe('Ze');
    expect(avatarLetters('', '')).toBe('?');
  });

  it('draws up to four avatars and counts the rest', () => {
    expect(avatarSplit(0)).toEqual({ shown: 0, extra: 0 });
    expect(avatarSplit(4)).toEqual({ shown: 4, extra: 0 });
    expect(avatarSplit(5)).toEqual({ shown: 4, extra: 1 });
    expect(avatarSplit(9)).toEqual({ shown: 4, extra: 5 });
  });
});
