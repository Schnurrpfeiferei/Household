// The avatar's files, exported from assets/avatar3d/chibi.blend. Metro needs each one named.

import manifest from '../../assets/avatar3d/export/manifest.json';

const files: Record<string, string | { uri: string }> = {
  'body_base.glb': require('../../assets/avatar3d/export/body_base.glb'),
  'hair_01.glb': require('../../assets/avatar3d/export/hair_01.glb'),
  'hair_02.glb': require('../../assets/avatar3d/export/hair_02.glb'),
  'top_01.glb': require('../../assets/avatar3d/export/top_01.glb'),
  'bottom_01.glb': require('../../assets/avatar3d/export/bottom_01.glb'),
  'face_01.glb': require('../../assets/avatar3d/export/face_01.glb'),
  'face_02.glb': require('../../assets/avatar3d/export/face_02.glb'),
  'face_03.glb': require('../../assets/avatar3d/export/face_03.glb'),
  'face_04.glb': require('../../assets/avatar3d/export/face_04.glb'),
  'face_05.glb': require('../../assets/avatar3d/export/face_05.glb'),
  'face_06.glb': require('../../assets/avatar3d/export/face_06.glb'),
  'anim_wave.glb': require('../../assets/avatar3d/export/anim_wave.glb'),
};

export function urlOf(file: string): string {
  const found = files[file];
  if (!found) throw new Error(`unknown model ${file}`);
  return typeof found === 'string' ? found : found.uri;
}

export { manifest };
