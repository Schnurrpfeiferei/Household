// The avatar's files, copied from art/chibi/export. Metro needs each one named.

import manifest from '../../assets/avatar3d/manifest.json';

const files: Record<string, string | { uri: string }> = {
  'body_base.glb': require('../../assets/avatar3d/body_base.glb'),
  'hair_01.glb': require('../../assets/avatar3d/hair_01.glb'),
  'hair_02.glb': require('../../assets/avatar3d/hair_02.glb'),
  'top_01.glb': require('../../assets/avatar3d/top_01.glb'),
  'bottom_01.glb': require('../../assets/avatar3d/bottom_01.glb'),
  'face_01.glb': require('../../assets/avatar3d/face_01.glb'),
  'face_02.glb': require('../../assets/avatar3d/face_02.glb'),
  'face_03.glb': require('../../assets/avatar3d/face_03.glb'),
  'face_04.glb': require('../../assets/avatar3d/face_04.glb'),
  'face_05.glb': require('../../assets/avatar3d/face_05.glb'),
  'face_06.glb': require('../../assets/avatar3d/face_06.glb'),
  'anim_wave.glb': require('../../assets/avatar3d/anim_wave.glb'),
};

export function urlOf(file: string): string {
  const found = files[file];
  if (!found) throw new Error(`unknown model ${file}`);
  return typeof found === 'string' ? found : found.uri;
}

export { manifest };
