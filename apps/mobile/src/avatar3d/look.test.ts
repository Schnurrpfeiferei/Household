import { describe, expect, it } from 'vitest';

import { DEFAULT_LOOK, STARTER_WORN } from '../features/avatar';
import { DEFAULT_FACE, lookOf } from './look';

describe('what the figure shows', () => {
  it('shows what is worn, the two colours and a face nobody chose', () => {
    expect(lookOf(DEFAULT_LOOK, STARTER_WORN)).toEqual({
      hair: 'hair_short',
      face: DEFAULT_FACE,
      top: 'top_plain_tshirt',
      bottom: 'bottom_jeans',
      shoes: 'shoes_sneakers',
      hairColor: DEFAULT_LOOK.hair_color,
      skin: DEFAULT_LOOK.skin,
    });
  });

  it('shows bare feet for an empty slot, and takes a face only from the app', () => {
    const bare = lookOf(DEFAULT_LOOK, STARTER_WORN.filter((w) => w.slot !== 'shoes'), 'face_sleepy');
    expect(bare.shoes).toBe('');
    expect(bare.face).toBe('face_sleepy');
  });
});
