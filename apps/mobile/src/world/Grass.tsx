// Grass (#313): thousands of little tufts on the island's meadows, drawn as one instanced mesh, coloured like the
// ground under them and swaying in the wind (a few lines added to the material's vertex shader). They grow where
// grass grows: not on sand, paths, the plaza, decks or in water. Calm mode keeps them still.
import { useFrame } from '@react-three/fiber';
import { useLayoutEffect, useMemo, useRef } from 'react';
import { BufferAttribute, BufferGeometry, Color, DoubleSide, InstancedMesh, Matrix4, MeshLambertMaterial, Quaternion, Vector3 } from 'three';

import { decks, groundAt, inland, onDeck, regionAt, toLine, wet, type WorldMap } from './map';
import type { Vec } from './motion';
import { random } from './scatter';
import { groundColour } from './Terrain';

/** Metres between tufts before jitter. */
const STEP = 0.85;

/** A tuft: five thin blades leaning out from the middle, as triangles. */
function tuft(): BufferGeometry {
  const blades = 5;
  const positions: number[] = [];
  const shade: number[] = [];
  for (let i = 0; i < blades; i++) {
    const a = (i / blades) * Math.PI * 2 + 0.4;
    const lean = 0.08 + (i % 2) * 0.06;
    const h = 0.32 + (i % 3) * 0.09;
    const w = 0.045;
    const cx = Math.cos(a);
    const cz = Math.sin(a);
    // Base left, base right, tip.
    positions.push(-cz * w, 0, cx * w, cz * w, 0, -cx * w, cx * lean, h, cz * lean);
    shade.push(0.62, 0.62, 1.12);
  }
  const g = new BufferGeometry();
  g.setAttribute('position', new BufferAttribute(new Float32Array(positions), 3));
  // How light each vertex is: dark at the root, bright at the tip, which also says how far it sways.
  g.setAttribute('shade', new BufferAttribute(new Float32Array(shade), 1));
  g.computeVertexNormals();
  return g;
}

/** Where tufts grow, with a size, a turn and a colour each. Seeded, so every device sees the same meadows. */
export function grassSpots(map: WorldMap): { at: Vec; y: number; scale: number; turn: number; colour: Color }[] {
  const rand = random(map.seed + 7);
  const out: { at: Vec; y: number; scale: number; turn: number; colour: Color }[] = [];
  const all = decks(map);
  for (let x = -map.half.x; x <= map.half.x; x += STEP) {
    for (let z = -map.half.z; z <= map.half.z; z += STEP) {
      const at = { x: x + (rand() - 0.5) * STEP, z: z + (rand() - 0.5) * STEP };
      const roll = rand();
      if (inland(map, at) < 6 || wet(map, at)) continue;
      if (regionAt(map, at) === 'sunfall_beach' && roll < 0.8) continue;
      if (map.paths.some((p) => toLine(at, p) < 1.5)) continue;
      if (Math.hypot(at.x - map.plaza.at.x, at.z - map.plaza.at.z) < map.plaza.radius + 0.5) continue;
      if (all.some((d) => onDeck(d, at, 0.6))) continue;
      if (map.plots.some((p) => Math.hypot(p.at.x - at.x, p.at.z - at.z) < 2.4)) continue;
      // Thinner in the village, thick in the meadow.
      const region = regionAt(map, at);
      if (region === 'village' && roll < 0.45) continue;
      const colour = groundColour(map, at).multiplyScalar(0.95 + roll * 0.25);
      out.push({ at, y: groundAt(map, at), scale: (region === 'bloom_meadow' ? 1.3 : 0.9) + roll * 0.6, turn: roll * Math.PI * 2, colour });
    }
  }
  return out;
}

export function Grass({ map, still }: { map: WorldMap; still?: boolean }) {
  const ref = useRef<InstancedMesh>(null);
  const spots = useMemo(() => grassSpots(map), [map]);
  const geometry = useMemo(tuft, []);
  const time = useRef({ value: 0 });
  const material = useMemo(() => {
    const m = new MeshLambertMaterial({ color: '#ffffff', side: DoubleSide });
    m.onBeforeCompile = (shader) => {
      shader.uniforms.time = time.current;
      shader.vertexShader = shader.vertexShader
        .replace('#include <common>', '#include <common>\nuniform float time;\nattribute float shade;\nvarying float vShade;')
        .replace(
          '#include <begin_vertex>',
          `#include <begin_vertex>
          vShade = shade;
          vec4 root = instanceMatrix * vec4(0.0, 0.0, 0.0, 1.0);
          float sway = (shade - 0.62) * 0.55;
          transformed.x += sin(time * 1.7 + root.x * 0.35 + root.z * 0.2) * 0.09 * sway;
          transformed.z += cos(time * 1.3 + root.z * 0.3) * 0.05 * sway;`,
        );
      shader.fragmentShader = shader.fragmentShader
        .replace('#include <common>', '#include <common>\nvarying float vShade;')
        .replace('#include <color_fragment>', '#include <color_fragment>\ndiffuseColor.rgb *= vShade;');
    };
    return m;
  }, []);
  useLayoutEffect(() => {
    const mesh = ref.current;
    if (!mesh) return;
    const m = new Matrix4();
    const q = new Quaternion();
    const up = new Vector3(0, 1, 0);
    spots.forEach((s, i) => {
      q.setFromAxisAngle(up, s.turn);
      m.compose(new Vector3(s.at.x, s.y - 0.02, s.at.z), q, new Vector3(s.scale, s.scale, s.scale));
      mesh.setMatrixAt(i, m);
      mesh.setColorAt(i, s.colour);
    });
    mesh.instanceMatrix.needsUpdate = true;
    if (mesh.instanceColor) mesh.instanceColor.needsUpdate = true;
    mesh.computeBoundingSphere();
  }, [spots]);
  useFrame((_, dt) => {
    if (!still) time.current.value += Math.min(dt, 0.1);
  });
  return <instancedMesh ref={ref} args={[geometry, material, spots.length]} receiveShadow frustumCulled={false} />;
}
