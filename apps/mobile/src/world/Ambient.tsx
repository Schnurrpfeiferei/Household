// Life in the air (#313): butterflies flutter over the meadows by day and fireflies glow at night, around wherever
// the avatar is. Built in code from a few triangles, so they need no files; calm mode keeps them away.
import { useFrame } from '@react-three/fiber';
import { useMemo, useRef, type MutableRefObject } from 'react';
import { AdditiveBlending, BufferAttribute, BufferGeometry, DoubleSide, type Group, type Points } from 'three';

import { groundAt, type WorldMap } from './map';
import type { Vec } from './motion';
import { random } from './scatter';

const WINGS = ['#ffd45c', '#ff9fc4', '#9fd7ff', '#ffffff', '#c7a6ff', '#ffb36b'];

/** One wing: a rounded triangle fan, hinged on the body's line (x = 0). */
function wing(): BufferGeometry {
  const g = new BufferGeometry();
  g.setAttribute('position', new BufferAttribute(new Float32Array([0, 0, 0.05, 0.16, 0, 0.12, 0.13, 0, -0.04, 0, 0, 0.05, 0.13, 0, -0.04, 0, 0, -0.07]), 3));
  g.computeVertexNormals();
  return g;
}

function Butterflies({ map, focus }: { map: WorldMap; focus: MutableRefObject<Vec> }) {
  const geometry = useMemo(wing, []);
  const flock = useMemo(() => {
    const rand = random(map.seed + 3);
    return Array.from({ length: 14 }, (_, i) => ({ dx: (rand() - 0.5) * 26, dz: (rand() - 0.5) * 22, phase: rand() * 10, speed: 0.4 + rand() * 0.5, colour: WINGS[i % WINGS.length] }));
  }, [map]);
  const refs = useRef<(Group | null)[]>([]);
  const t = useRef(0);
  useFrame((_, dt) => {
    t.current += Math.min(dt, 0.1);
    const home = focus.current;
    flock.forEach((b, i) => {
      const g = refs.current[i];
      if (!g) return;
      const k = t.current * b.speed + b.phase;
      // Each loops a lazy figure eight near the avatar, rising and dipping.
      const x = home.x + b.dx + Math.sin(k) * 2.4;
      const z = home.z + b.dz + Math.sin(k * 2) * 1.2;
      g.position.set(x, groundAt(map, { x, z }) + 0.9 + Math.sin(k * 3) * 0.35, z);
      g.rotation.y = Math.atan2(Math.cos(k) * 2.4, Math.cos(k * 2) * 2.4);
      const flap = Math.sin(t.current * 18 + b.phase) * 0.9;
      (g.children[0] as Group).rotation.z = flap;
      (g.children[1] as Group).rotation.z = Math.PI - flap;
    });
  });
  return (
    <>
      {flock.map((b, i) => (
        <group key={i} ref={(g) => void (refs.current[i] = g)} scale={1.3}>
          {[0, 1].map((side) => (
            <mesh key={side} geometry={geometry}>
              <meshBasicMaterial color={b.colour} side={DoubleSide} />
            </mesh>
          ))}
        </group>
      ))}
    </>
  );
}

function Fireflies({ map, focus }: { map: WorldMap; focus: MutableRefObject<Vec> }) {
  const count = 60;
  const seeds = useMemo(() => {
    const rand = random(map.seed + 5);
    return Array.from({ length: count }, () => ({ dx: (rand() - 0.5) * 34, dz: (rand() - 0.5) * 28, phase: rand() * 20 }));
  }, [map]);
  const geometry = useMemo(() => {
    const g = new BufferGeometry();
    g.setAttribute('position', new BufferAttribute(new Float32Array(count * 3), 3));
    return g;
  }, []);
  const ref = useRef<Points>(null);
  const t = useRef(0);
  useFrame((_, dt) => {
    t.current += Math.min(dt, 0.1);
    const pos = geometry.getAttribute('position') as BufferAttribute;
    const home = focus.current;
    seeds.forEach((s, i) => {
      const k = t.current * 0.3 + s.phase;
      const x = home.x + s.dx + Math.sin(k) * 1.5;
      const z = home.z + s.dz + Math.cos(k * 1.3) * 1.5;
      pos.setXYZ(i, x, groundAt(map, { x, z }) + 0.6 + Math.sin(k * 2.1) * 0.5, z);
    });
    pos.needsUpdate = true;
    if (ref.current) (ref.current.material as { opacity: number }).opacity = 0.65 + Math.sin(t.current * 3) * 0.3;
  });
  return (
    <points ref={ref} geometry={geometry} frustumCulled={false}>
      <pointsMaterial color="#fff3a0" size={0.22} transparent opacity={0.9} blending={AdditiveBlending} depthWrite={false} />
    </points>
  );
}

export function Ambient({ map, focus, night }: { map: WorldMap; focus: MutableRefObject<Vec>; night: boolean }) {
  return night ? <Fireflies map={map} focus={focus} /> : <Butterflies map={map} focus={focus} />;
}
