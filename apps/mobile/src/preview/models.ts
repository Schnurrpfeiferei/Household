// The avatar's files, made from assets/avatar3d/avatar3d.blend. Metro needs each one named.

import manifest from '../../assets/avatar3d/export/manifest.json';

const files: Record<string, string | { uri: string }> = {
  'body_base.glb': require('../../assets/avatar3d/export/body_base.glb'),
  'hair_01.glb': require('../../assets/avatar3d/export/hair_01.glb'),
  'hair_02.glb': require('../../assets/avatar3d/export/hair_02.glb'),
  'top_01.glb': require('../../assets/avatar3d/export/top_01.glb'),
  'top_02.glb': require('../../assets/avatar3d/export/top_02.glb'),
  'top_03.glb': require('../../assets/avatar3d/export/top_03.glb'),
  'top_04.glb': require('../../assets/avatar3d/export/top_04.glb'),
  'bottom_01.glb': require('../../assets/avatar3d/export/bottom_01.glb'),
  'bottom_02.glb': require('../../assets/avatar3d/export/bottom_02.glb'),
  'shoes_01.glb': require('../../assets/avatar3d/export/shoes_01.glb'),
  'shoes_02.glb': require('../../assets/avatar3d/export/shoes_02.glb'),
  'face_01.glb': require('../../assets/avatar3d/export/face_01.glb'),
  'face_02.glb': require('../../assets/avatar3d/export/face_02.glb'),
  'face_03.glb': require('../../assets/avatar3d/export/face_03.glb'),
  'face_04.glb': require('../../assets/avatar3d/export/face_04.glb'),
  'face_05.glb': require('../../assets/avatar3d/export/face_05.glb'),
  'face_06.glb': require('../../assets/avatar3d/export/face_06.glb'),
  'anim_wave.glb': require('../../assets/avatar3d/export/anim_wave.glb'),
  // The other colours of a textured item. The first colour is inside its GLB.
  'top_02_mint.png': require('../../assets/avatar3d/textures/top_02_mint.png'),
  'top_02_yellow.png': require('../../assets/avatar3d/textures/top_02_yellow.png'),
  'top_02_stripes.png': require('../../assets/avatar3d/textures/top_02_stripes.png'),
  'top_03_red.png': require('../../assets/avatar3d/textures/top_03_red.png'),
  'top_03_green.png': require('../../assets/avatar3d/textures/top_03_green.png'),
  'top_03_stripes.png': require('../../assets/avatar3d/textures/top_03_stripes.png'),
  'top_04_grey.png': require('../../assets/avatar3d/textures/top_04_grey.png'),
  'top_04_orange.png': require('../../assets/avatar3d/textures/top_04_orange.png'),
  'top_04_teal.png': require('../../assets/avatar3d/textures/top_04_teal.png'),
  'bottom_02_black.png': require('../../assets/avatar3d/textures/bottom_02_black.png'),
  'bottom_02_light.png': require('../../assets/avatar3d/textures/bottom_02_light.png'),
  'bottom_02_olive.png': require('../../assets/avatar3d/textures/bottom_02_olive.png'),
  'shoes_01_blue.png': require('../../assets/avatar3d/textures/shoes_01_blue.png'),
  'shoes_01_mint.png': require('../../assets/avatar3d/textures/shoes_01_mint.png'),
  'shoes_01_lilac.png': require('../../assets/avatar3d/textures/shoes_01_lilac.png'),
  'shoes_02_red.png': require('../../assets/avatar3d/textures/shoes_02_red.png'),
  'shoes_02_navy.png': require('../../assets/avatar3d/textures/shoes_02_navy.png'),
  'shoes_02_black.png': require('../../assets/avatar3d/textures/shoes_02_black.png'),
};

export function urlOf(file: string): string {
  const found = files[file];
  if (!found) throw new Error(`unknown file ${file}`);
  return typeof found === 'string' ? found : found.uri;
}

export { manifest };
