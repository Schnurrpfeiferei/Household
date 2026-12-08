// @ts-expect-error The app has no Node types; vitest runs this in Node.
import { readFileSync } from 'node:fs';
import { AnimationMixer, Texture, Vector3, type Object3D, type SkinnedMesh } from 'three';
import { GLTFLoader } from 'three/addons/loaders/GLTFLoader.js';
import { describe, expect, it } from 'vitest';

import manifest from '../../assets/avatar3d/export/manifest.json';
import { bindToRig } from './rig';

// Textures need a browser to decode, so each one is replaced with an empty texture.
async function load(file: string) {
  const data = readFileSync(new URL(`../../assets/avatar3d/export/${file}`, import.meta.url));
  const loader = new GLTFLoader().register(() => ({ name: 'no-textures', loadTexture: () => Promise.resolve(new Texture()) }));
  return loader.parseAsync(data.buffer.slice(data.byteOffset, data.byteOffset + data.byteLength), '');
}

describe('the shared skeleton', () => {
  it('takes every item, and the wave moves it with the body', async () => {
    const rig = (await load('body_base.glb')).scene;
    const meshes: SkinnedMesh[] = [];
    for (const file of manifest.items.map((item) => item.file)) {
      meshes.push(...bindToRig((await load(file)).scene, rig));
    }
    for (const mesh of meshes) {
      for (const bone of mesh.skeleton.bones) expect(rig.getObjectByName(bone.name)).toBe(bone);
    }

    const [clip] = (await load('anim_wave.glb')).animations;
    expect(clip.name).toBe('wave');
    const hand = rig.getObjectByName('handR') as Object3D;
    rig.updateMatrixWorld(true);
    const rest = hand.getWorldPosition(new Vector3());
    const mixer = new AnimationMixer(rig);
    mixer.clipAction(clip).play();
    mixer.update(clip.duration / 2);
    rig.updateMatrixWorld(true);
    expect(hand.getWorldPosition(new Vector3()).distanceTo(rest)).toBeGreaterThan(0.2);
  });
});
