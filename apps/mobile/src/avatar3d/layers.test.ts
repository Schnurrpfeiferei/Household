// @ts-expect-error The app has no Node types; vitest runs this in Node.
import { existsSync, readFileSync } from 'node:fs';
import { describe, expect, it } from 'vitest';

import manifest from '../../assets/avatar3d/export/manifest.json';
import { DEFAULT_LOOK, STARTER_WORN } from '../features/avatar';
import { layersOf, nearestColor } from './layers';
import { lookOf } from './look';

const generated = readFileSync(new URL('./sprites.generated.ts', import.meta.url), 'utf8') as string;
const names = new Set([...generated.matchAll(/^ {2}'([^']+)':/gm)].map((m) => m[1]));

describe('the layers of a phone', () => {
  it('stack the body, its underwear, shoes, bottoms, top, hair and then the face', () => {
    expect(layersOf(lookOf(DEFAULT_LOOK, STARTER_WORN))).toEqual([
      'body:f4c7a4',
      'underwear:f2f2ee',
      'item:shoes_sneakers',
      'item:bottom_jeans',
      'item:top_plain_tshirt',
      'hair:hair_short:7a4e32',
      'face:face_friendly',
    ]);
  });

  it('leave out bare feet and an item they do not know, and drop the foot under shoes that cover it', () => {
    const bare = lookOf(DEFAULT_LOOK, [{ slot: 'top', item: 'top_cape' }, { slot: 'hair', item: 'hair_braids' }]);
    expect(layersOf(bare)).toEqual(['body:f4c7a4', 'underwear:f2f2ee', 'hair:hair_braids:7a4e32', 'face:face_friendly']);
    const baby = lookOf(DEFAULT_LOOK, [{ slot: 'shoes', item: 'shoes_baby_mint' }]);
    expect(layersOf(baby)[0]).toBe('body:f4c7a4:nofeet');
    // An item in the wrong slot is not drawn.
    expect(layersOf(lookOf(DEFAULT_LOOK, [{ slot: 'shoes', item: 'top_hoodie' }]))).toEqual(['body:f4c7a4', 'underwear:f2f2ee', 'face:face_friendly']);
  });

  it('take the nearest colour when the server offers one the pictures lack', () => {
    expect(nearestColor('#F4C7A5', manifest.colors.skin.options)).toBe('#F4C7A4');
    expect(layersOf({ ...lookOf(DEFAULT_LOOK, []), skin: '#000000', hairColor: '#FFFFFF', underwearColor: '#000001', hair: 'hair_short' })).toEqual(['body:6b4230', 'underwear:2e2f34', 'hair:hair_short:e58aa8', 'face:face_friendly']);
  });

  it('all have a picture, for every look the editor can make', () => {
    const skins = manifest.colors.skin.options;
    const hairs = manifest.colors.hair.options;
    const slots = ['top', 'bottom', 'shoes', 'hair'] as const;
    const items = manifest.items.filter((i) => i.slot !== 'face');
    for (const item of items) {
      expect(names.has(item.slot === 'hair' ? `hair:${item.id}:${hairs[0].slice(1).toLowerCase()}` : `item:${item.id}`), item.id).toBe(true);
      if (item.slot !== 'hair') expect(names.has(`tile:${item.id}`), item.id).toBe(true);
      const look = lookOf(DEFAULT_LOOK, [{ slot: item.slot as (typeof slots)[number], item: item.id }]);
      for (const skin of skins) for (const hairColor of hairs) {
        for (const layer of layersOf({ ...look, skin, hairColor })) expect(names.has(layer), layer).toBe(true);
      }
      for (const underwearColor of manifest.colors.underwear.options) {
        for (const layer of layersOf({ ...look, underwearColor })) expect(names.has(layer), layer).toBe(true);
      }
    }
    for (const face of manifest.items.filter((i) => i.slot === 'face')) expect(names.has(`face:${face.id}`)).toBe(true);
  });

  it('are files that exist', () => {
    const files = [...generated.matchAll(/require\('\.\.\/\.\.\/([^']+)'\)/g)].map((m) => m[1]);
    expect(files.length).toBe(names.size);
    for (const file of files) expect(existsSync(new URL(`../../${file}`, import.meta.url)), file).toBe(true);
  });
});
