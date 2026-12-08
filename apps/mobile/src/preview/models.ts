// The avatar's files, made from assets/avatar3d/avatar3d.blend. Metro needs each one named.

import manifest from '../../assets/avatar3d/export/manifest.json';

const files: Record<string, string | { uri: string }> = {
  'body_base.glb': require('../../assets/avatar3d/export/body_base.glb'),
  'hair_braids.glb': require('../../assets/avatar3d/export/hair_braids.glb'),
  'hair_short.glb': require('../../assets/avatar3d/export/hair_short.glb'),
  'top_tank.glb': require('../../assets/avatar3d/export/top_tank.glb'),
  'top_bunny_tshirt.glb': require('../../assets/avatar3d/export/top_bunny_tshirt.glb'),
  'top_hoodie.glb': require('../../assets/avatar3d/export/top_hoodie.glb'),
  'top_open_hoodie.glb': require('../../assets/avatar3d/export/top_open_hoodie.glb'),
  'top_plain_tshirt.glb': require('../../assets/avatar3d/export/top_plain_tshirt.glb'),
  'bottom_briefs.glb': require('../../assets/avatar3d/export/bottom_briefs.glb'),
  'bottom_jeans.glb': require('../../assets/avatar3d/export/bottom_jeans.glb'),
  'shoes_baby.glb': require('../../assets/avatar3d/export/shoes_baby.glb'),
  'shoes_sneakers.glb': require('../../assets/avatar3d/export/shoes_sneakers.glb'),
  'face_friendly.glb': require('../../assets/avatar3d/export/face_friendly.glb'),
  'face_laughing.glb': require('../../assets/avatar3d/export/face_laughing.glb'),
  'face_curious.glb': require('../../assets/avatar3d/export/face_curious.glb'),
  'face_sleepy.glb': require('../../assets/avatar3d/export/face_sleepy.glb'),
  'face_cheeky.glb': require('../../assets/avatar3d/export/face_cheeky.glb'),
  'face_determined.glb': require('../../assets/avatar3d/export/face_determined.glb'),
  'anim_wave.glb': require('../../assets/avatar3d/export/anim_wave.glb'),
  // The other colours of a textured item. The first colour is inside its GLB.
  'top_bunny_tshirt_mint.png': require('../../assets/avatar3d/textures/top_bunny_tshirt_mint.png'),
  'top_bunny_tshirt_yellow.png': require('../../assets/avatar3d/textures/top_bunny_tshirt_yellow.png'),
  'top_bunny_tshirt_stripes.png': require('../../assets/avatar3d/textures/top_bunny_tshirt_stripes.png'),
  'top_hoodie_red.png': require('../../assets/avatar3d/textures/top_hoodie_red.png'),
  'top_hoodie_green.png': require('../../assets/avatar3d/textures/top_hoodie_green.png'),
  'top_hoodie_stripes.png': require('../../assets/avatar3d/textures/top_hoodie_stripes.png'),
  'top_open_hoodie_grey.png': require('../../assets/avatar3d/textures/top_open_hoodie_grey.png'),
  'top_open_hoodie_orange.png': require('../../assets/avatar3d/textures/top_open_hoodie_orange.png'),
  'top_open_hoodie_teal.png': require('../../assets/avatar3d/textures/top_open_hoodie_teal.png'),
  'bottom_jeans_black.png': require('../../assets/avatar3d/textures/bottom_jeans_black.png'),
  'bottom_jeans_light.png': require('../../assets/avatar3d/textures/bottom_jeans_light.png'),
  'bottom_jeans_olive.png': require('../../assets/avatar3d/textures/bottom_jeans_olive.png'),
  'shoes_baby_blue.png': require('../../assets/avatar3d/textures/shoes_baby_blue.png'),
  'shoes_baby_mint.png': require('../../assets/avatar3d/textures/shoes_baby_mint.png'),
  'shoes_baby_lilac.png': require('../../assets/avatar3d/textures/shoes_baby_lilac.png'),
  'shoes_sneakers_red.png': require('../../assets/avatar3d/textures/shoes_sneakers_red.png'),
  'shoes_sneakers_navy.png': require('../../assets/avatar3d/textures/shoes_sneakers_navy.png'),
  'shoes_sneakers_black.png': require('../../assets/avatar3d/textures/shoes_sneakers_black.png'),
};

export function urlOf(file: string): string {
  const found = files[file];
  if (!found) throw new Error(`unknown file ${file}`);
  return typeof found === 'string' ? found : found.uri;
}

export { manifest };
