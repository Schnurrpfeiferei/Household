// @ts-expect-error The app has no Node types; vitest runs this in Node.
import { existsSync } from 'node:fs';
import { describe, expect, it } from 'vitest';

import manifest from '../../assets/avatar3d/export/manifest.json';
import en from '../i18n/locales/en.json';
import { AVATAR_ITEMS, AvatarItem, colourOf, itemTexts, pieceOf } from './items';

const asset = (path: string) => new URL(`../../assets/avatar3d/${path}`, import.meta.url);

describe('3D avatar items', () => {
  it('has one enum entry for every item in the manifest', () => {
    expect(Object.values(AvatarItem).sort()).toEqual(manifest.items.map((item) => item.id).sort());
  });

  it('has the files and the names they point at', () => {
    for (const item of manifest.items) {
      const entry = AVATAR_ITEMS[item.id as AvatarItem];
      expect(existsSync(asset(`export/${entry.file}`)), entry.file).toBe(true);
      if (item.texture) expect(existsSync(asset(`textures/${item.texture}`)), item.texture).toBe(true);
      if (entry.name) expect(en, entry.name).toHaveProperty([entry.name]);
    }
  });
});

describe('the names of items', () => {
  it('names every colour of every piece, in all the words the editor needs', () => {
    for (const item of manifest.items) {
      if (item.slot === 'face') continue;
      const texts = itemTexts(item.id);
      expect(texts, item.id).not.toBeNull();
      if (item.slot === 'hair') {
        expect(texts?.colour).toBeNull();
        continue;
      }
      expect(en, texts?.colour ?? item.id).toHaveProperty([texts?.colour ?? '']);
      expect(en, texts?.piece).toHaveProperty([texts?.piece ?? '']);
    }
    expect(itemTexts('face_friendly')).toBeNull();
    expect(itemTexts('top_cape')).toBeNull();
  });

  it('tells a colour from the piece it belongs to', () => {
    expect(pieceOf('top_hoodie_red')).toBe('top_hoodie');
    expect(pieceOf('top_hoodie')).toBe('top_hoodie');
    expect(colourOf('top_hoodie_red')).toBe('red');
    expect(colourOf('top_hoodie')).toBe('blue');
    expect(colourOf('top_bunny_tshirt_stripes')).toBe('stripes');
  });
});
