import { describe, expect, it } from 'vitest';

import { initials, normalizeHandle, pictureMime } from './region';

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
