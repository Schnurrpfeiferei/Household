import { describe, expect, it } from 'vitest';

import { idleClip, walkClip } from './walk';

describe('made clips', () => {
  it('drives the rig bones by name and loops', () => {
    const walk = walkClip();
    expect(walk.tracks.map((t) => t.name)).toContain('thighL.quaternion');
    for (const track of walk.tracks) {
      const size = track.getValueSize();
      const first = Array.from(track.values.slice(0, size));
      const last = Array.from(track.values.slice(-size));
      first.forEach((v, i) => expect(last[i]).toBeCloseTo(v));
    }
    expect(walk.validate()).toBe(true);
    expect(idleClip().validate()).toBe(true);
  });
});
