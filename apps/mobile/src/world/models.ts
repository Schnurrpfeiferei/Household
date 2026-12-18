// The world's models made with Tripo (docs/design/3D-ASSETS.md): trees, rocks and flowers, the plaza fountain,
// bridges, the pier, houses, dungeon gates, furniture and boost items. Loaded once each, then copied.
// The list of files is modelFiles.ts.

import { Box3, Group, Vector3, type Mesh, type MeshStandardMaterial, type Object3D } from 'three';
import { GLTFLoader } from 'three/addons/loaders/GLTFLoader.js';

import { hasWorldModel, MODELS, uri } from './modelFiles';

export { hasWorldModel };

/**
 * Models whose front looks along +x as Tripo made them (most of its furniture, the houses and the gates); `placed`
 * turns them a quarter so that, like the rest of the world, their front looks along +z.
 */
const FRONT_ALONG_X = new Set([
  'sofa',
  'workbench',
  'bookshelf',
  'fireplace',
  'dresser',
  'stove',
  'fish_tank',
  'fossil_display',
  'shell_lamp',
  'bed_single',
  'armchair',
  'house_cottage',
  'house_cabin',
  'mossy_burrow',
  'tide_cave',
  'ember_hollow',
  'sky_spire',
  'night_garden',
  'house_manor',
  'house_windmill',
  'house_bakery',
  'house_tower',
  'house_treehouse',
  'house_mushroom',
  'house_lighthouse',
  'bench',
  'fence',
  'flower_bed',
  'garden_arch',
  'cart',
  'market_stall',
  'mailbox',
  'signpost',
  'scarecrow',
  'creature_statue',
  'picnic_table',
]);
/** Models that Tripo stood on their edge: laid flat before anything else. */
const ON_EDGE = new Set(['rug_round']);

const cache = new Map<string, Promise<Object3D>>();

/** The model of `key` as it was made (one shared copy: clone it before changing it); null without a model. */
export function worldModel(key: string): Promise<Object3D> | null {
  const source = MODELS[key];
  if (source === undefined) return null;
  let found = cache.get(key);
  if (!found) {
    found = new GLTFLoader().loadAsync(uri(source)).then((gltf) => {
      gltf.scene.traverse((o) => {
        const mesh = o as Mesh;
        const material = mesh.isMesh ? (mesh.material as MeshStandardMaterial) : null;
        // Soft and a little matte, like the rest of the island.
        if (material?.isMeshStandardMaterial) {
          material.metalness = 0;
          material.roughness = Math.max(material.roughness, 0.75);
        }
      });
      let root: Object3D = gltf.scene;
      if (ON_EDGE.has(key)) {
        root = new Group();
        gltf.scene.rotation.z = Math.PI / 2;
        root.add(gltf.scene);
      }
      root.userData.facing = FRONT_ALONG_X.has(key) ? -Math.PI / 2 : 0;
      return root;
    });
    found.catch(() => cache.delete(key));
    cache.set(key, found);
  }
  return found;
}

/**
 * Loads every model of `keys` (each once), reporting the share done from 0 to 1. Resolves when all have loaded or
 * failed, so a loading screen can cover the scene until nothing would pop in.
 */
export function preloadWorld(keys: string[], onProgress?: (done: number) => void): Promise<void> {
  const list = [...new Set(keys)].filter((k) => hasWorldModel(k));
  if (list.length === 0) {
    onProgress?.(1);
    return Promise.resolve();
  }
  let done = 0;
  return Promise.all(
    list.map((k) =>
      worldModel(k)!.then(
        () => undefined,
        () => undefined,
      ).finally(() => onProgress?.(++done / list.length)),
    ),
  ).then(() => undefined);
}

/** Lets every mesh of `model` cast and take shadows. */
export function shadowed<T extends Object3D>(model: T, cast = true): T {
  model.traverse((o) => {
    if ((o as Mesh).isMesh) {
      o.castShadow = cast;
      o.receiveShadow = true;
    }
  });
  return model;
}

/** How to size a model: to a height, or to fit a footprint (width along x, depth along z) and a height. */
export type Fit = { height: number } | { width: number; depth: number; height?: number };

/**
 * A copy of `model` scaled by `fit`, standing on y = 0 with its middle at x = z = 0, turned `turn` radians first
 * (after its front was turned to look along +z).
 * Scaling is uniform unless `stretch` is set, which fills the footprint exactly (bridges, rugs).
 */
export function placed(model: Object3D, fit: Fit, turn = 0, stretch = false): Object3D {
  const copy = model.clone(true);
  copy.rotation.y = turn + ((model.userData.facing as number | undefined) ?? 0);
  copy.updateMatrixWorld(true);
  const box = new Box3().setFromObject(copy);
  const size = box.getSize(new Vector3());
  const middle = box.getCenter(new Vector3());
  copy.position.x -= middle.x;
  copy.position.y -= box.min.y;
  copy.position.z -= middle.z;
  const holder = new Group();
  holder.add(copy);
  if (!('width' in fit)) {
    holder.scale.setScalar(fit.height / Math.max(size.y, 0.001));
  } else {
    const f = fit as { width: number; depth: number; height?: number };
    const sx = f.width / Math.max(size.x, 0.001);
    const sz = f.depth / Math.max(size.z, 0.001);
    if (stretch) holder.scale.set(sx, f.height !== undefined ? f.height / Math.max(size.y, 0.001) : Math.min(sx, sz), sz);
    else {
      let s = Math.min(sx, sz);
      if (f.height !== undefined) s = Math.min(s, f.height / Math.max(size.y, 0.001));
      holder.scale.setScalar(s);
    }
  }
  return holder;
}
