import { AnimationClip, QuaternionKeyframeTrack, VectorKeyframeTrack } from 'three';
import { describe, expect, it } from 'vitest';

import { creatureClips } from './clips';

const walk = () =>
  new AnimationClip('preset:quadruped:walk', 2, [
    // Forward by 1 over the clip, with a bob of 0.1 in the middle.
    new VectorKeyframeTrack('Root.position', [0, 1, 2], [0, 0, 0, 0, 0.1, 0.5, 0, 0, 1]),
    new QuaternionKeyframeTrack('Leg.quaternion', [0, 2], [0, 0, 0, 1, 0, 0, 0, 1]),
  ]);

describe('creature clips', () => {
  it('names the clips by move, whatever Tripo called them', () => {
    const clips = creatureClips([new AnimationClip('idle', 1, []), walk(), new AnimationClip('preset:aquatic:march', 1, []), new AnimationClip('wave', 1, [])]);
    expect(Object.keys(clips).sort()).toEqual(['idle', 'walk']);
    expect(clips.walk?.name).toBe('walk');
    expect(clips.jump).toBeUndefined();
  });

  it('takes a march for a walk', () => {
    expect(creatureClips([new AnimationClip('preset:serpentine:march', 1, [])]).walk).toBeDefined();
  });

  it('plays a walk on the spot but keeps its bob', () => {
    const original = walk();
    const values = Array.from(creatureClips([original]).walk!.tracks[0].values);
    expect(values[2]).toBeCloseTo(0);
    expect(values[5]).toBeCloseTo(0);
    expect(values[8]).toBeCloseTo(0);
    expect(values[4]).toBeCloseTo(0.1);
    // The model's own clip is left as it was.
    expect(original.tracks[0].values[8]).toBe(1);
  });
});
