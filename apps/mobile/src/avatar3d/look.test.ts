import { describe, expect, it } from 'vitest';

import { DEFAULT_LOOK, STARTER_WORN } from '../features/avatar';
import { DEFAULT_FACE, lookOf } from './look';

describe('what the figure shows', () => {
  it('shows what is worn, the three colours and a face nobody chose', () => {
    expect(lookOf(DEFAULT_LOOK, STARTER_WORN)).toEqual({
      hair: 'hair_short',
      face: DEFAULT_FACE,
      top: 'top_plain_tshirt',
      bottom: 'bottom_jeans',
      shoes: 'shoes_sneakers',
      hairColor: DEFAULT_LOOK.hair_color,
      skin: DEFAULT_LOOK.skin,
      underwearColor: DEFAULT_LOOK.underwear_color,
    });
  });

  it('shows white underwear when the server does not know the colour yet', () => {
    const older = { skin: DEFAULT_LOOK.skin, hair_color: DEFAULT_LOOK.hair_color } as typeof DEFAULT_LOOK;
    expect(lookOf(older, STARTER_WORN).underwearColor).toBe(DEFAULT_LOOK.underwear_color);
  });

  it('shows bare feet for an empty slot, and takes a face only from the app', () => {
    const bare = lookOf(DEFAULT_LOOK, STARTER_WORN.filter((w) => w.slot !== 'shoes'), 'face_sleepy');
    expect(bare.shoes).toBe('');
    expect(bare.face).toBe('face_sleepy');
  });
});
