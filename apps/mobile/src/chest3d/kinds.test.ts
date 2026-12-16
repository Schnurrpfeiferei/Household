import { describe, expect, it } from 'vitest';

import { KNOWN_CHESTS } from '../features/quests';
import { CHEST_KINDS, chestKind } from './kinds';

describe('the 3D chest models', () => {
  it('cover every chest the server knows', () => {
    for (const kind of KNOWN_CHESTS) expect(CHEST_KINDS[kind], kind).toBeDefined();
  });
  it('tell silver and gold apart by the rail', () => {
    expect(chestKind('silver').rail).not.toBe(chestKind('golden').rail);
    expect(chestKind('wooden').rail).toBeUndefined();
  });
  it('draw an unknown chest as a wooden one', () => {
    expect(chestKind('mystery')).toEqual(CHEST_KINDS.wooden);
  });
});
