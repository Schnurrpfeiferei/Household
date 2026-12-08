// Runs inside the browser of render-avatar-sprites.mjs: draws the pictures a
// phone composes (see src/avatar3d/pictures.native.tsx) from the same models and
// the same code as the web's live figure.

import { dress, loadFigure, manifest, type Figure, type Look } from '../../src/avatar3d/figure';
import { createThumbnails } from '../../src/avatar3d/thumbnails';

const BASE_MESHES = [...manifest.base.alwaysVisible, ...Object.values(manifest.base.zones)];
const NOTHING: Look = { hair: '', face: '', top: '', bottom: '', shoes: '', hairColor: manifest.colors.hair.default, skin: manifest.colors.skin.default };

let studio: ReturnType<typeof createThumbnails>;

type Layer = { look: Partial<Look>; body: boolean; /** The item whose model is hidden again, though it still decides what of the body shows. */ bare?: string; width: number; height: number };
type Window2 = { start: () => Promise<void>; layer: (spec: Layer) => string; tile: (id: string) => string };

(window as unknown as Window2).start = async () => {
  const file = (name: string) => `/assets/avatar3d/${name.endsWith('.png') ? 'textures' : 'export'}/${name}`;
  studio = createThumbnails(await loadFigure(file, { wave: false }));
};

(window as unknown as Window2).layer = ({ look, body, bare, width, height }) =>
  studio.figure({ ...NOTHING, ...look }, width, height, (figure: Figure) => {
    // A layer is the items alone: the body is drawn by its own layer. (Each call starts from a visible body.)
    for (const name of BASE_MESHES) figure.root.getObjectByName(name)!.visible = body;
    if (bare) for (const model of figure.models) for (const mesh of model.meshes) mesh.visible = false;
  });

(window as unknown as Window2).tile = (id) => {
  const item = manifest.items.find((one) => one.id === id)!;
  return studio.clothing(item);
};
