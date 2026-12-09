// @ts-expect-error The app has no Node types; vitest runs this in Node.
import { readFileSync } from 'node:fs';
import { describe, expect, it } from 'vitest';

import { KNOWN_CHESTS } from '../features/quests';

const generated = readFileSync(new URL('./chests.generated.ts', import.meta.url), 'utf8') as string;

describe('the chest pictures', () => {
  it('exist, shut to open, for every chest the server knows', () => {
    for (const kind of KNOWN_CHESTS) {
      const block = generated.split(`  ${kind}: [`)[1]?.split('  ],')[0] ?? '';
      expect(block.match(/require\(/g)?.length, kind).toBe(8);
    }
  });
});
