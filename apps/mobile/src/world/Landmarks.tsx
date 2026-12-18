// The island's built things (#254): the houses on the village plots, the plaza fountain, the bridges and the pier,
// and the dungeon gates. Each uses its Tripo model (docs/design/3D-ASSETS.md), with a placeholder shape while it
// loads or if it fails.
import { useEffect, useMemo, useState } from 'react';
import { Box3, Vector3, type Object3D } from 'three';
import { GLTFLoader } from 'three/addons/loaders/GLTFLoader.js';

import { placed, shadowed, worldModel, type Fit } from './models';
import { groundAt, standAt, type Building, type Deck, type DungeonGate, type Plot, type WorldMap } from './map';

type Source = number | string | { uri: string };
const MODELS: Partial<Record<Building, Source>> = {
  house: require('../../assets/world/export/house.glb'),
  farm_house: require('../../assets/world/export/farm_house.glb'),
};
export const uri = (m: Source) => (typeof m === 'string' ? m : typeof m === 'number' ? String(m) : m.uri);

/** The two Blender houses, loaded once each. */
const loaded = new Map<string, Promise<Object3D>>();
function loadHouse(source: Source): Promise<Object3D> {
  const key = uri(source);
  let found = loaded.get(key);
  if (!found) {
    found = new GLTFLoader().loadAsync(key).then((gltf) => gltf.scene);
    found.catch(() => loaded.delete(key));
    loaded.set(key, found);
  }
  return found;
}

/** Loads the houses that are not Tripo models, for the loading screen. */
export const preloadLandmarks = (): Promise<unknown> => Promise.allSettled(Object.values(MODELS).map((m) => loadHouse(m!)));

/** A model loaded once, scaled to `height` metres and standing on the ground; nothing for an empty source. */
export function useModel(source: Source, height: number): Object3D | null {
  const [model, setModel] = useState<Object3D | null>(null);
  useEffect(() => {
    let gone = false;
    if (source === '') return;
    loadHouse(source).then(
      (scene) => {
        if (gone) return;
        const root = shadowed(scene.clone(true));
        const size = new Box3().setFromObject(root).getSize(new Vector3());
        root.scale.setScalar(height / Math.max(size.y, 0.001));
        const scaled = new Box3().setFromObject(root);
        root.position.y -= scaled.min.y;
        setModel(root);
      },
      () => undefined,
    );
    return () => {
      gone = true;
    };
  }, [source, height]);
  return model;
}

/**
 * A world model fitted by `fit`, or null until it has loaded. With `lengthwise`, a model longer across than deep is
 * turned a quarter first, so a bridge or pier runs along its deck.
 */
export function useWorldModel(key: string, fit: Fit, stretch = false, lengthwise = false): Object3D | null {
  const [model, setModel] = useState<Object3D | null>(null);
  const shape = JSON.stringify(fit);
  useEffect(() => {
    let gone = false;
    worldModel(key)?.then(
      (m) => {
        if (gone) return;
        const size = new Box3().setFromObject(m).getSize(new Vector3());
        setModel(shadowed(placed(m, JSON.parse(shape) as Fit, lengthwise && size.x > size.z ? Math.PI / 2 : 0, stretch)));
      },
      () => undefined,
    );
    return () => {
      gone = true;
    };
  }, [key, shape, stretch, lengthwise]);
  return model;
}

function House({ plot, y }: { plot: Plot; y: number }) {
  const source = MODELS[plot.model];
  const model = useModel(source ?? '', 3);
  // Our home, the manor, is the biggest house in the village.
  const made = useWorldModel(source ? '' : plot.model, plot.model === 'house_manor' ? { width: 7.4, depth: 7.4, height: 6.2 } : { height: 3.4 });
  const copy = useMemo(() => (source ? (model?.clone(true) ?? null) : made), [source, model, made]);
  return copy ? <primitive object={copy} position={[plot.at.x, y, plot.at.z]} rotation={[0, plot.turn, 0]} /> : null;
}

const WOOD = '#a8774e';
const DARK_WOOD = '#7d5636';

function Planks({ deck, model: key }: { deck: Deck; model: 'bridge' | 'pier' }) {
  const model = useWorldModel(key, { width: deck.width, depth: deck.length, height: 1.2 }, true, true);
  if (model) return <primitive object={model} position={[deck.at.x, 0, deck.at.z]} rotation={[0, deck.turn, 0]} />;
  const posts = [-1, 1].flatMap((side) => [-0.5, 0, 0.5].map((t) => [side * (deck.width / 2), t * deck.length] as const));
  return (
    <group position={[deck.at.x, 0, deck.at.z]} rotation={[0, deck.turn, 0]}>
      <mesh position={[0, 0.25, 0]}>
        <boxGeometry args={[deck.width, 0.2, deck.length]} />
        <meshToonMaterial color={WOOD} />
      </mesh>
      {[-1, 1].map((side) => (
        <mesh key={side} position={[side * (deck.width / 2 - 0.08), 0.75, 0]}>
          <boxGeometry args={[0.12, 0.1, deck.length]} />
          <meshToonMaterial color={DARK_WOOD} />
        </mesh>
      ))}
      {posts.map(([x, z], i) => (
        <mesh key={i} position={[x - Math.sign(x) * 0.08, 0.1, z]}>
          <boxGeometry args={[0.16, 1.4, 0.16]} />
          <meshToonMaterial color={DARK_WOOD} />
        </mesh>
      ))}
    </group>
  );
}

/** A rune colour per dungeon, so the gates tell themselves apart from afar. */
const RUNES: Record<string, string> = {
  mossy_burrow: '#8fe07a',
  ember_hollow: '#ff8a4c',
  tide_cave: '#5fd3f0',
  sky_spire: '#c9b8ff',
  night_garden: '#ffd86b',
};

function Gate({ gate, y }: { gate: DungeonGate; y: number }) {
  const model = useWorldModel(gate.key, { width: 5.5, depth: 5.5, height: 5.5 });
  if (model) return <primitive object={model} position={[gate.at.x, y, gate.at.z]} rotation={[0, gate.turn, 0]} />;
  return (
    <group position={[gate.at.x, y, gate.at.z]} rotation={[0, gate.turn, 0]}>
      <mesh position={[0, 0.6, -1.4]}>
        <dodecahedronGeometry args={[2.4, 0]} />
        <meshToonMaterial color="#8d8a84" />
      </mesh>
      {[-1.5, 1.5].map((x) => (
        <mesh key={x} position={[x, 1.3, 0]}>
          <boxGeometry args={[0.7, 2.6, 0.7]} />
          <meshToonMaterial color="#b4aca0" />
        </mesh>
      ))}
      <mesh position={[0, 2.85, 0]}>
        <boxGeometry args={[3.9, 0.6, 0.85]} />
        <meshToonMaterial color="#a39a8d" />
      </mesh>
      <mesh position={[0, 1.2, 0.05]}>
        <planeGeometry args={[2.3, 2.4]} />
        <meshBasicMaterial color="#1b1726" />
      </mesh>
      <mesh position={[0, 2.85, 0.45]}>
        <sphereGeometry args={[0.18, 8, 6]} />
        <meshBasicMaterial color={RUNES[gate.key] ?? '#ffffff'} />
      </mesh>
    </group>
  );
}

function Fountain({ map }: { map: WorldMap }) {
  const { at } = map.plaza;
  const y = groundAt(map, at);
  const model = useWorldModel('plaza_fountain', { width: 3.6, depth: 3.6, height: 2.4 });
  const paving = (
    <mesh position={[0, 0.04, 0]}>
      <cylinderGeometry args={[map.plaza.radius, map.plaza.radius + 0.2, 0.3, 24]} />
      <meshToonMaterial color="#d6ccb8" />
    </mesh>
  );
  if (model)
    return (
      <group position={[at.x, y, at.z]}>
        {paving}
        <primitive object={model} position={[0, 0.19, 0]} />
      </group>
    );
  return (
    <group position={[at.x, y, at.z]}>
      {paving}
      <mesh position={[0, 0.25, 0]}>
        <cylinderGeometry args={[1.6, 1.7, 0.5, 14]} />
        <meshToonMaterial color="#c9c1b2" />
      </mesh>
      <mesh position={[0, 0.46, 0]}>
        <cylinderGeometry args={[1.35, 1.35, 0.05, 14]} />
        <meshToonMaterial color="#7cc9e8" />
      </mesh>
      <mesh position={[0, 0.9, 0]}>
        <cylinderGeometry args={[0.18, 0.25, 1, 8]} />
        <meshToonMaterial color="#c9c1b2" />
      </mesh>
      <mesh position={[0, 1.45, 0]}>
        <sphereGeometry args={[0.3, 8, 6]} />
        <meshToonMaterial color="#9fdcf2" />
      </mesh>
    </group>
  );
}

export function Landmarks({ map }: { map: WorldMap }) {
  return (
    <>
      <Fountain map={map} />
      {map.plots.map((p, i) => (
        <House key={i} plot={p} y={groundAt(map, p.at)} />
      ))}
      {map.bridges.map((d, i) => (
        <Planks key={i} deck={d} model="bridge" />
      ))}
      <Planks deck={map.pier} model="pier" />
      {map.dungeons.map((g) => (
        <Gate key={g.key} gate={g} y={standAt(map, g.at)} />
      ))}
    </>
  );
}
