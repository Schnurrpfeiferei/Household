// @ts-expect-error The app has no Node types; vitest runs this in Node.
import { existsSync } from 'node:fs';
import { describe, expect, it } from 'vitest';

import manifest from '../../assets/avatar3d/export/manifest.json';
import en from '../i18n/locales/en.json';
import { AVATAR_ITEMS, AvatarItem } from './items';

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
