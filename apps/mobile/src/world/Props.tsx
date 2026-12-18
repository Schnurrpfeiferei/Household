// The island's growth drawn in bulk (#254): one instanced mesh per part of each kind (a pine's trunk, its two cones),
// so hundreds of trees, rocks and flowers cost a few draw calls. Each kind uses its Tripo model
// (docs/design/3D-ASSETS.md), with a placeholder shape while it loads or if it fails.
import { useEffect, useLayoutEffect, useMemo, useRef, useState } from 'react';
import {
  BufferGeometry,
  Color,
  ConeGeometry,
  CylinderGeometry,
  DodecahedronGeometry,
  IcosahedronGeometry,
  InstancedMesh,
  Matrix4,
  Mesh,
  MeshBasicMaterial,
  type MeshStandardMaterial,
  MeshToonMaterial,
  Quaternion,
  SphereGeometry,
  Vector3,
  type Material,
} from 'three';
import { mergeGeometries } from 'three/addons/utils/BufferGeometryUtils.js';

import { placed, worldModel } from './models';
import type { Prop, PropKind } from './scatter';

interface Part {
  geometry: BufferGeometry;
  /** Hidden once gathered today (a flower, a shell, a tree's fruit). */
  pickable?: boolean;
  /** One colour, or a palette picked by the prop's tint. */
  color: string | string[];
  /** Unlit, so it glows at night. */
  glow?: boolean;
  /** A model's own material; `color` is then ignored. */
  material?: Material;
}

const at = (g: BufferGeometry, y: number, x = 0, z = 0) => g.translate(x, y, z);
const TRUNK = '#8a5a3b';
const LEAVES = ['#5c9e5a', '#6aa85f', '#4f8f55', '#78b064', '#5a9a6a'];

function fruits(): BufferGeometry {
  const spots = [
    [0.7, 1.9, 0.4],
    [-0.6, 2.2, 0.5],
    [0.1, 1.7, 0.85],
    [-0.3, 2.5, -0.6],
    [0.6, 2.4, -0.5],
  ];
  return mergeGeometries(spots.map(([x, y, z]) => at(new SphereGeometry(0.22, 7, 5), y, x * 1.15, z * 1.15)));
}

const PARTS: Record<PropKind, () => Part[]> = {
  pine: () => [
    { geometry: at(new CylinderGeometry(0.15, 0.22, 1, 6), 0.5), color: TRUNK },
    { geometry: at(new ConeGeometry(1.1, 2.2, 7), 1.9), color: '#3f7d4e' },
    { geometry: at(new ConeGeometry(0.75, 1.6, 7), 2.9), color: '#4b8c57' },
  ],
  oak: () => [
    { geometry: at(new CylinderGeometry(0.18, 0.26, 1.3, 6), 0.65), color: TRUNK },
    { geometry: at(new IcosahedronGeometry(1.25, 0), 2.2), color: LEAVES },
  ],
  fruit_tree: () => [
    { geometry: at(new CylinderGeometry(0.15, 0.22, 1.2, 6), 0.6), color: TRUNK },
    { geometry: at(new SphereGeometry(1.05, 8, 6), 2.0), color: '#6db35f' },
    { geometry: fruits(), color: ['#d9483b', '#f29a38', '#c9d44a'], pickable: true },
  ],
  palm: () => [
    { geometry: at(new CylinderGeometry(0.11, 0.18, 2.8, 6), 1.4), color: '#a47b54' },
    { geometry: at(new ConeGeometry(1.7, 0.6, 7), 2.9), color: '#5aa65a' },
  ],
  rock: () => [{ geometry: at(new DodecahedronGeometry(0.6, 0).scale(1, 0.7, 1), 0.25), color: ['#9a9a92', '#8f8a80', '#a8a39a', '#93968f', '#9e958a'] }],
  boulder: () => [{ geometry: at(new DodecahedronGeometry(1.4, 0).scale(1, 0.8, 1), 0.8), color: ['#a08f7a', '#b3906c', '#98806a', '#a7957f', '#b09a7c'] }],
  bush: () => [{ geometry: at(new IcosahedronGeometry(0.6, 0), 0.45), color: ['#4f9a4f', '#5aa45a', '#468c4c', '#63a95b', '#4a9456'] }],
  flower: () => [
    { geometry: at(new CylinderGeometry(0.02, 0.02, 0.3, 4), 0.15), color: '#4f8f45', pickable: true },
    { geometry: at(new SphereGeometry(0.13, 6, 5), 0.32), color: ['#f28fb0', '#f6d04d', '#ffffff', '#b48cf2', '#f2774e'], pickable: true },
  ],
  mushroom: () => [
    { geometry: at(new CylinderGeometry(0.06, 0.08, 0.3, 6), 0.15), color: '#f2ead8', pickable: true },
    { geometry: at(new SphereGeometry(0.2, 8, 4, 0, Math.PI * 2, 0, Math.PI / 2), 0.28), color: ['#9fe8ff', '#c7a6ff', '#ffd27a', '#9fffc9', '#ff9fd8'], glow: true, pickable: true },
  ],
  shell: () => [{ geometry: at(new ConeGeometry(0.16, 0.12, 7), 0.06), color: ['#f6e7d8', '#f2b8a0', '#e9e4c8', '#ff8f80'], pickable: true }],
  reed: () => [{ geometry: mergeGeometries([at(new ConeGeometry(0.05, 1.2, 4), 0.6), at(new ConeGeometry(0.04, 1, 4), 0.5, 0.15, 0.05), at(new ConeGeometry(0.04, 0.9, 4), 0.45, -0.1, 0.1)]), color: '#7a9a4a' }],
};

function Instances({ part, props }: { part: Part; props: Prop[] }) {
  const ref = useRef<InstancedMesh>(null);
  const material = useMemo<Material>(
    () => part.material ?? (part.glow ? new MeshBasicMaterial({ color: '#ffffff' }) : new MeshToonMaterial({ color: Array.isArray(part.color) ? '#ffffff' : part.color })),
    [part],
  );
  useLayoutEffect(() => {
    const mesh = ref.current;
    if (!mesh) return;
    const m = new Matrix4();
    const q = new Quaternion();
    const up = new Vector3(0, 1, 0);
    const c = new Color();
    props.forEach((p, i) => {
      q.setFromAxisAngle(up, p.turn);
      m.compose(new Vector3(p.at.x, p.y, p.at.z), q, new Vector3(p.scale, p.scale, p.scale));
      mesh.setMatrixAt(i, m);
      if (Array.isArray(part.color) && !part.material) mesh.setColorAt(i, c.set(part.color[p.tint % part.color.length]));
    });
    mesh.instanceMatrix.needsUpdate = true;
    if (mesh.instanceColor) mesh.instanceColor.needsUpdate = true;
    mesh.computeBoundingSphere();
  }, [props, part]);
  return <instancedMesh ref={ref} args={[part.geometry, material, props.length]} castShadow receiveShadow frustumCulled={false} />;
}

/** All props of the island, grouped by kind. Props whose index is in `picked` lose their pickable parts. */
export function Props({ props, picked }: { props: Prop[]; picked: ReadonlySet<number> }) {
  const models = useModelParts();
  const groups = useMemo(() => {
    const by = new Map<string, { all: Prop[]; left: Prop[]; parts: Part[] }>();
    props.forEach((p, i) => {
      const key = modelKey(p);
      const group = by.get(key) ?? { all: [], left: [], parts: models.get(key) ?? parts(p.kind) };
      by.set(key, group);
      group.all.push(p);
      if (!picked.has(i)) group.left.push(p);
    });
    return [...by.entries()].map(([kind, { parts: list, ...lists }]) => ({ kind, lists, parts: list }));
  }, [props, picked, models]);
  return (
    <>
      {groups.flatMap(({ kind, lists, parts: list }) =>
        list.map((part, i) => {
          const shown = part.pickable ? lists.left : lists.all;
          // A new count needs a new instanced mesh, so the key changes with it.
          return <Instances key={`${kind}-${i}-${shown.length}-${part.material ? "model" : "shape"}`} part={part} props={shown} />;
        }),
      )}
    </>
  );
}

/** The parts of a kind, made once and shared. */
const made = new Map<PropKind, Part[]>();
function parts(kind: PropKind): Part[] {
  let list = made.get(kind);
  if (!list) {
    list = PARTS[kind]();
    made.set(kind, list);
  }
  return list;
}

// ---------------------------------------------------------------- models

/** How tall each model stands at scale 1, matching the placeholder it replaces. */
const MODEL_HEIGHT: Record<string, number> = {
  pine: 3.7,
  oak: 3.4,
  fruit_tree: 3,
  palm: 3.3,
  rock: 0.75,
  boulder: 2,
  bush: 1,
  flower: 0.45,
  mushroom: 0.45,
  reed: 1.2,
  shell: 0.16,
  conch: 0.2,
  sand_dollar: 0.06,
  coral: 0.35,
};
/** Every model the island's growth uses, for the loading screen. */
export const PROP_MODELS = Object.keys(MODEL_HEIGHT).filter((k) => k !== 'fruit_tree');
const SHELLS = ['shell', 'conch', 'sand_dollar', 'coral'];
const PICKABLE = new Set(['flower', 'mushroom', 'shell', 'conch', 'sand_dollar', 'coral']);

/** The model a prop is drawn with: a shell's tint picks among four beach finds. */
const modelKey = (p: Prop) => (p.kind === 'shell' ? SHELLS[p.tint % SHELLS.length] : p.kind);

/**
 * The parts of each model once loaded: every mesh of it, scaled and centred into one geometry each, so the
 * instancing above draws them like the placeholders. A fruit tree is the oak's model with the placeholder's fruit,
 * which can be picked.
 */
function useModelParts(): ReadonlyMap<string, Part[]> {
  const [ready, setReady] = useState<ReadonlyMap<string, Part[]>>(new Map());
  useEffect(() => {
    let gone = false;
    const keys = Object.keys(MODEL_HEIGHT).filter((k) => k !== 'fruit_tree');
    Promise.all(
      keys.map((key) =>
        (worldModel(key) ?? Promise.reject(new Error(key))).then(
          (model) => [key, modelParts(model, MODEL_HEIGHT[key], PICKABLE.has(key), key === 'mushroom')] as const,
          () => null,
        ),
      ),
    ).then((loaded) => {
      if (gone) return;
      const out = new Map<string, Part[]>();
      for (const entry of loaded) if (entry) out.set(entry[0], entry[1]);
      const oak = out.get('oak');
      if (oak) {
        const scale = MODEL_HEIGHT.fruit_tree / MODEL_HEIGHT.oak;
        out.set('fruit_tree', [
          ...oak.map((part) => ({ ...part, geometry: part.geometry.clone().scale(scale, scale, scale) })),
          parts('fruit_tree')[2],
        ]);
      }
      setReady(out);
    });
    return () => {
      gone = true;
    };
  }, []);
  return ready;
}

function modelParts(model: Parameters<typeof placed>[0], height: number, pickable: boolean, glow: boolean): Part[] {
  const fitted = placed(model, { height });
  fitted.updateMatrixWorld(true);
  const out: Part[] = [];
  fitted.traverse((o) => {
    const mesh = o as Mesh;
    if (!mesh.isMesh) return;
    let material = mesh.material as MeshStandardMaterial;
    if (glow && material.isMeshStandardMaterial) {
      // Glowcaps light up the night, as the placeholders did.
      material = material.clone();
      material.emissive.set('#ffffff');
      material.emissiveMap = material.map;
      material.emissiveIntensity = 0.3;
    }
    out.push({ geometry: mesh.geometry.clone().applyMatrix4(mesh.matrixWorld), color: '#ffffff', material, pickable });
  });
  return out;
}
