// The island's ground and the water around it (#254, #313): one mesh of the whole island, raised by `groundAt` and coloured
// per region, with sand along the coast, dirt paths and the stone plaza. The sea is one flat plane that also shows
// through where the river and the ponds are cut below it.
import { useMemo } from 'react';
import { BufferAttribute, Color, PlaneGeometry } from 'three';

import { SEA, groundAt, inland, regionAt, smooth, toLine, type WorldMap } from './map';
import type { Vec } from './motion';

const SAND = new Color('#ecd9a6');
const WET_SAND = new Color('#c9b27e');
const DIRT = new Color('#c29a6b');

/** The grass colour at `at`, blended between the two nearest region hearts. */
function grass(map: WorldMap, at: Vec, out: Color): Color {
  let first = { d: Infinity, c: '' };
  let second = { d: Infinity, c: '' };
  for (const r of map.regions) {
    if (r.key === 'sunfall_beach' || r.key === 'mistbrook') continue;
    const d = Math.hypot(at.x - r.at.x, at.z - r.at.z) - (r.key === 'village' ? 6 : 0);
    if (d < first.d) {
      second = first;
      first = { d, c: r.ground };
    } else if (d < second.d) second = { d, c: r.ground };
  }
  return out.set(first.c).lerp(new Color(second.c), 0.5 * (1 - smooth(0, 14, second.d - first.d)));
}

/** The ground colour at `at`. */
export function groundColour(map: WorldMap, at: Vec, out = new Color()): Color {
  const coast = inland(map, at);
  if (coast < 1) return out.copy(WET_SAND);
  grass(map, at, out);
  if (regionAt(map, at) === 'sunfall_beach') out.lerp(SAND, 1 - smooth(5, 11, coast));
  const path = Math.min(...map.paths.map((p) => toLine(at, p)));
  if (path < 1.6) out.lerp(DIRT, 0.85 * (1 - smooth(0.7, 1.6, path)));
  if (groundAt(map, at) < SEA + 0.1) out.lerp(WET_SAND, 0.7);
  // A little patchiness, so the grass is not one flat colour.
  const patch = 0.06 * Math.sin(at.x * 0.9 + Math.cos(at.z * 0.7) * 2) * Math.cos(at.z * 0.8 - at.x * 0.3);
  return out.offsetHSL(0, 0, patch);
}

export function Terrain({ map, onTap }: { map: WorldMap; onTap: (at: Vec) => void }) {
  const geometry = useMemo(() => {
    const width = map.half.x * 2.6;
    const depth = map.half.z * 2.6;
    const g = new PlaneGeometry(width, depth, Math.round(width), Math.round(depth));
    g.rotateX(-Math.PI / 2);
    const pos = g.getAttribute('position');
    const colours = new Float32Array(pos.count * 3);
    const c = new Color();
    for (let i = 0; i < pos.count; i++) {
      const at = { x: pos.getX(i), z: pos.getZ(i) };
      pos.setY(i, groundAt(map, at));
      groundColour(map, at, c).toArray(colours, i * 3);
    }
    g.setAttribute('color', new BufferAttribute(colours, 3));
    g.computeVertexNormals();
    return g;
  }, [map]);
  return (
    <>
      <mesh geometry={geometry} receiveShadow onClick={(e) => onTap({ x: e.point.x, z: e.point.z })}>
        <meshToonMaterial vertexColors />
      </mesh>
      <mesh position={[0, SEA, 0]} rotation={[-Math.PI / 2, 0, 0]}>
        <planeGeometry args={[map.half.x * 8, map.half.z * 8]} />
        <meshToonMaterial color="#6fc0e2" transparent opacity={0.9} />
      </mesh>
    </>
  );
}

