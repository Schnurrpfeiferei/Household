// Runs inside the browser of render-avatar-sprites.mjs: draws the pictures a
// phone composes (see src/avatar3d/pictures.native.tsx) from the same models and
// the same code as the web's live figure.

import type { Material, Mesh } from 'three';

import { dress, loadFigure, manifest, type Figure, type Look } from '../../src/avatar3d/figure';
import { createThumbnails } from '../../src/avatar3d/thumbnails';

const BASE_MESHES = [...manifest.base.alwaysVisible, ...Object.values(manifest.base.zones)];
/** The underwear is a layer of its own, so that its colour is free. */
const UNDERWEAR = 'body_underwear';
const NOTHING: Look = { hair: '', face: '', top: '', bottom: '', shoes: '', hairColor: manifest.colors.hair.default, skin: manifest.colors.skin.default, underwearColor: manifest.colors.underwear.default };

let studio: ReturnType<typeof createThumbnails>;

type Layer = { look: Partial<Look>; body: boolean; /** Draws the underwear alone: the body only hides what is behind it. */ underwear?: boolean; /** The item whose model is hidden again, though it still decides what of the body shows. */ bare?: string; width: number; height: number };
type Window2 = { start: () => Promise<void>; layer: (spec: Layer) => string; tile: (id: string) => string };

(window as unknown as Window2).start = async () => {
  const file = (name: string) => `/assets/avatar3d/${name.endsWith('.png') ? 'textures' : 'export'}/${name}`;
  studio = createThumbnails(await loadFigure(file, { wave: false }));
};

(window as unknown as Window2).layer = ({ look, body, underwear, bare, width, height }) =>
  studio.figure({ ...NOTHING, ...look }, width, height, (figure: Figure) => {
    // A layer is the items alone, but the body still hides what is behind it (the hair fills the
    // face, and the head is in front of that), so it is drawn without colour. (Each call starts afresh.)
    for (const name of BASE_MESHES) {
      const mesh = figure.root.getObjectByName(name) as Mesh;
      mesh.visible = true;
      (mesh.material as Material).colorWrite = underwear ? name === UNDERWEAR : body && name !== UNDERWEAR;
    }
    if (bare) for (const model of figure.models) for (const mesh of model.meshes) mesh.visible = false;
  });

(window as unknown as Window2).tile = (id) => {
  const item = manifest.items.find((one) => one.id === id)!;
  return studio.clothing(item);
};
