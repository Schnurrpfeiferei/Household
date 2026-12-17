// Loads a creature's model as a three.js group: centred on the ground, facing +z and scaled to a height,
// so the chest opening and the world can place it without knowing the model. Cached per species.
// Rigged models come with an animator that plays their idle, walk and jump clips (#306).

import { AnimationMixer, Box3, Group, LoopOnce, LoopRepeat, Vector3, type AnimationAction, type AnimationClip, type Mesh, type MeshStandardMaterial, type Object3D } from 'three';
import { GLTFLoader } from 'three/addons/loaders/GLTFLoader.js';
import { clone as cloneSkinned } from 'three/addons/utils/SkeletonUtils.js';

import { CREATURE_FACING, creatureClips, type CreatureMove } from './clips';
import { creatureModelUrl } from './models';

type Loaded = { scene: Object3D; clips: AnimationClip[] };

const cache = new Map<string, Promise<Loaded>>();

function fetchModel(url: string): Promise<Loaded> {
  let found = cache.get(url);
  if (!found) {
    found = new GLTFLoader().loadAsync(url).then((gltf) => {
      gltf.scene.traverse((o) => {
        const mesh = o as Mesh;
        if (!mesh.isMesh) return;
        // A skinned mesh's box is its rest pose; a clip may move it outside, so it is never culled.
        mesh.frustumCulled = false;
        // Soft and a little matte, like the chests and the avatar.
        const material = mesh.material as MeshStandardMaterial;
        if (material.isMeshStandardMaterial) {
          material.metalness = 0;
          material.roughness = Math.max(material.roughness, 0.7);
        }
      });
      return { scene: gltf.scene, clips: gltf.animations };
    });
    // A failed load is tried again next time.
    found.catch(() => cache.delete(url));
    cache.set(url, found);
  }
  return found;
}

/** Plays a creature's clips. Moves the model lacks are left to the caller's own bob and hop. */
export type CreatureAnimator = {
  /** Whether the model has this clip. */
  has(move: CreatureMove): boolean;
  /** Fades to a looping move; idle falls back to a slowed walk, then to standing still. */
  loop(move: 'idle' | 'walk'): void;
  /** Plays a jump once, then goes back to the move that looped before. */
  jump(): void;
  /** Advances the clips by `seconds`. */
  update(seconds: number): void;
  /** Stops every clip. */
  dispose(): void;
};

function animatorFor(root: Object3D, clips: AnimationClip[]): CreatureAnimator | null {
  const moves = creatureClips(clips);
  if (!moves.idle && !moves.walk && !moves.jump) return null;
  const mixer = new AnimationMixer(root);
  const actions: Partial<Record<CreatureMove, AnimationAction>> = {};
  for (const [move, clip] of Object.entries(moves) as [CreatureMove, AnimationClip][]) actions[move] = mixer.clipAction(clip);
  let looping: AnimationAction | null = null;
  let looped: 'idle' | 'walk' | null = null;

  const fadeTo = (next: AnimationAction | null, speed: number) => {
    if (next === looping) {
      if (next) next.timeScale = speed;
      return;
    }
    looping?.fadeOut(0.25);
    if (next) {
      next.reset().setLoop(LoopRepeat, Infinity).fadeIn(0.25).play();
      next.timeScale = speed;
    }
    looping = next;
  };

  const animator: CreatureAnimator = {
    has: (move) => Boolean(actions[move]),
    loop(move) {
      looped = move;
      if (move === 'walk') fadeTo(actions.walk ?? null, 1);
      // Without an idle clip a slow walk reads as breathing and shifting weight.
      else fadeTo(actions.idle ?? actions.walk ?? null, actions.idle ? 1 : 0.25);
    },
    jump() {
      const jump = actions.jump;
      if (!jump) return;
      looping?.fadeOut(0.1);
      looping = null;
      jump.reset().setLoop(LoopOnce, 1).fadeIn(0.1).play();
      jump.clampWhenFinished = false;
    },
    update(seconds) {
      mixer.update(seconds);
      const jump = actions.jump;
      if (jump && !looping && !jump.isRunning() && looped) animator.loop(looped);
    },
    dispose() {
      mixer.stopAllAction();
      mixer.uncacheRoot(root);
    },
  };
  return animator;
}

/**
 * The model of `species`, `height` metres tall, its feet at y = 0 and its middle at x = z = 0; null for a
 * species without a model. Each call gets its own copy, so two scenes can show the same species. A rigged
 * model's animator is in `userData.animator` (read it with `creatureAnimator`).
 */
export async function loadCreature(species: string, height: number): Promise<Group | null> {
  const url = creatureModelUrl(species);
  if (!url) return null;
  const loaded = await fetchModel(url);
  const model = cloneSkinned(loaded.scene);
  const scene = new Group();
  scene.add(model);
  scene.rotation.y = CREATURE_FACING;
  scene.updateMatrixWorld(true);
  const box = new Box3().setFromObject(scene);
  const size = box.getSize(new Vector3());
  const middle = box.getCenter(new Vector3());
  scene.position.set(-middle.x, -box.min.y, -middle.z);
  const holder = new Group();
  holder.add(scene);
  holder.scale.setScalar(height / Math.max(size.y, 0.001));
  holder.name = `creature:${species}`;
  const animator = animatorFor(model, loaded.clips);
  if (animator) {
    animator.loop('idle');
    holder.userData.animator = animator;
  }
  return holder;
}

/** The animator of a group from `loadCreature`, or null for a model without clips. */
export function creatureAnimator(model: Object3D | null | undefined): CreatureAnimator | null {
  return (model?.userData.animator as CreatureAnimator | undefined) ?? null;
}
