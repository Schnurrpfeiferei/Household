// The 3D figure without any screen: loading the models onto one skeleton, and
// dressing it. Only three.js is used here, so the same code runs in the app and
// in the script that renders the pictures for phones (`scripts/render-avatar-sprites.mjs`).

import { AnimationMixer, SRGBColorSpace, TextureLoader, type Mesh, type MeshStandardMaterial, type Object3D, type SkinnedMesh, type Texture } from 'three';
import { GLTFLoader } from 'three/addons/loaders/GLTFLoader.js';

import manifest from '../../assets/avatar3d/export/manifest.json';
import { bindToRig } from './rig';

export { manifest };

/** One item id per slot (`shoes` is empty for bare feet), and three colours. */
export type Look = { hair: string; face: string; top: string; bottom: string; shoes: string; hairColor: string; skin: string; underwearColor: string };

export type Figure = {
  root: Object3D;
  /** One per model file: the colours of an item share it. */
  models: { file: string; meshes: SkinnedMesh[]; maps: (Texture | null)[] }[];
  textures: Map<string, Texture>;
  mixer: AnimationMixer;
};

/** Loads the body, every item and the wave onto one skeleton. `urlOf` says where a file of the manifest is. */
export async function loadFigure(urlOf: (file: string) => string, options: { wave?: boolean } = {}): Promise<Figure> {
  const { wave: waving = true } = options;
  const loader = new GLTFLoader();
  const load = (file: string) => loader.loadAsync(urlOf(file));
  const files = [...new Set(manifest.items.map((item) => item.file))];
  const names = manifest.items.flatMap((item) => item.texture ?? []);
  const [body, wave, parts, images] = await Promise.all([
    load(manifest.base.file),
    load(manifest.animations[0].file),
    Promise.all(files.map(load)),
    Promise.all(names.map((name) => new TextureLoader().loadAsync(urlOf(name)))),
  ]);
  const root = body.scene;
  const models = files.map((file, i) => {
    const meshes = bindToRig(parts[i].scene, root);
    return { file, meshes, maps: meshes.map((mesh) => (mesh.material as MeshStandardMaterial).map) };
  });
  for (const texture of images) {
    // As glTF stores its own textures.
    texture.flipY = false;
    texture.colorSpace = SRGBColorSpace;
  }
  const textures = new Map(names.map((name, i) => [name, images[i]]));
  // Culling uses the rest pose's bounds, which a waving arm leaves.
  root.traverse((o) => {
    o.frustumCulled = false;
  });
  const mixer = new AnimationMixer(root);
  // The clip starts and ends in the rest pose, so it loops without a jump.
  if (waving) mixer.clipAction(wave.animations[0]).play();
  return { root, models, textures, mixer };
}

function paint(root: Object3D, name: string, color: string) {
  root.traverse((o) => {
    const material = (o as Mesh).material as MeshStandardMaterial | undefined;
    if (material?.name === name) material.color.set(color);
  });
}

/** Shows exactly the items of `look` on the figure, in its colours. */
export function dress(figure: Figure, look: Look) {
  // One item per slot.
  const worn = manifest.items.filter((item) => look[item.slot as keyof Look] === item.id);
  for (const model of figure.models) {
    const item = worn.find((one) => one.file === model.file);
    model.meshes.forEach((mesh, i) => {
      mesh.visible = !!item;
      if (!item) return;
      const material = mesh.material as MeshStandardMaterial;
      material.map = item.texture ? (figure.textures.get(item.texture) ?? null) : model.maps[i];
      // An item without a texture takes its colour directly.
      if (material.name === manifest.colors.cloth.material) material.color.set(item.swatch ?? manifest.colors.cloth.default);
    });
  }
  // A worn item can hide the skin it covers, such as the feet inside a shoe.
  const hidden = new Set(worn.flatMap((item) => item.hides as string[]));
  for (const [zone, name] of Object.entries(manifest.base.zones)) {
    const skin = figure.root.getObjectByName(name);
    if (skin) skin.visible = !hidden.has(zone);
  }
  paint(figure.root, manifest.colors.skin.material, look.skin);
  paint(figure.root, manifest.colors.hair.material, look.hairColor);
  paint(figure.root, manifest.colors.underwear.material, look.underwearColor);
}
