// Inside a house (#257): a square room of tiles with two walls, the furniture of the layout and the avatar at the
// door. Furniture uses its Tripo model (docs/design/3D-ASSETS.md), fitted to its tiles, with a placeholder shape
// while it loads or when a piece has none. Tapping the floor or a piece reports the tile, for decorating.
import { Canvas, useFrame, useThree } from '@react-three/fiber';
import { useEffect, useState, type ReactNode } from 'react';
import { LoopRepeat, type Bone, type Object3D } from 'three';

import { dress, loadFigure, type Figure, type Look } from '../avatar3d/figure';
import { urlOf } from '../avatar3d/models';
import { footprint, type CatalogPiece, type HouseLayout } from '../features/house';
import { placed, worldModel } from './models';
import { idleClip } from './walk';

/** Metres per tile. */
export const TILE = 0.8;
const WALL = 2.6;

export const WALLPAPER_COLOURS: Record<string, string> = {
  cream: '#f3e9d2',
  mint: '#cdeedd',
  rose: '#f6d3d8',
  sky: '#cfe6f7',
  sage: '#d3dfc4',
  lilac: '#e2d6f2',
  wood_panel: '#b98b5e',
  night: '#2f3a5c',
};
export const FLOOR_COLOURS: Record<string, string> = {
  oak: '#c8965f',
  birch: '#e3c999',
  walnut: '#7b5236',
  tiles_white: '#eeeeea',
  terracotta: '#c9714f',
  carpet_blue: '#5f7fb8',
  moss: '#7fa86a',
  stone: '#a9a49b',
};

const WOOD = '#a8774e';
const DARK = '#6f4a2f';
const CLOTH: Record<string, string> = { bed_single: '#7fb2e5', bed_double: '#e58f9e', sofa: '#e8c05a', armchair: '#9b7fd4' };

/** The tallest each model may stand, in metres; the footprint bounds it too. Rugs lie flat. */
const TALLEST: Record<string, number> = {
  bed_single: 0.9,
  bed_double: 0.9,
  table_round: 0.8,
  table_long: 0.8,
  chair: 1,
  stool: 0.5,
  armchair: 1,
  sofa: 1,
  workbench: 1,
  dresser: 1.1,
  bookshelf: 1.9,
  lamp_floor: 1.6,
  glowcap_lamp: 1.3,
  moon_lamp: 1.1,
  shell_lamp: 0.9,
  plant_pot: 1,
  flower_vase: 0.6,
  fruit_bowl: 0.35,
  fish_tank: 1.2,
  fossil_display: 1.4,
  fireplace: 1.5,
  stove: 1.1,
};
const FLAT = new Set(['rug_round', 'rug_long']);

/** A piece of furniture: its model fitted to `w` by `d` metres, or the placeholder shape until it has loaded. */
function Piece({ piece, w, d }: { piece: string; w: number; d: number }): ReactNode {
  const [model, setModel] = useState<Object3D | null>(null);
  useEffect(() => {
    let gone = false;
    setModel(null);
    worldModel(piece)?.then(
      (m) => {
        if (gone) return;
        setModel(FLAT.has(piece) ? placed(m, { width: w * 0.95, depth: d * 0.95, height: 0.03 }, 0, true) : placed(m, { width: w, depth: d, height: TALLEST[piece] ?? 1.2 }));
      },
      () => undefined,
    );
    return () => {
      gone = true;
    };
  }, [piece, w, d]);
  return model ? <primitive object={model} /> : <Shape piece={piece} w={w} d={d} />;
}

/** Placeholder furniture, `w` by `d` metres, centred on the origin, standing on y = 0. */
function Shape({ piece, w, d }: { piece: string; w: number; d: number }): ReactNode {
  const box = (x: number, y: number, z: number, sx: number, sy: number, sz: number, color: string, key?: string | number) => (
    <mesh key={key ?? `${x},${y},${z}`} position={[x, y, z]}>
      <boxGeometry args={[sx, sy, sz]} />
      <meshToonMaterial color={color} />
    </mesh>
  );
  const glow = (y: number, r: number, color: string) => (
    <mesh position={[0, y, 0]}>
      <sphereGeometry args={[r, 10, 8]} />
      <meshBasicMaterial color={color} />
    </mesh>
  );
  const legs = (h: number) => [-1, 1].flatMap((sx) => [-1, 1].map((sz) => box(sx * (w / 2 - 0.08), h / 2, sz * (d / 2 - 0.08), 0.08, h, 0.08, DARK, `${sx}${sz}`)));
  switch (piece) {
    case 'bed_single':
    case 'bed_double':
      return (
        <>
          {box(0, 0.2, 0, w - 0.05, 0.4, d - 0.05, WOOD)}
          {box(0, 0.48, 0.1, w - 0.15, 0.16, d - 0.35, '#ffffff')}
          {box(0, 0.58, 0.25, w - 0.12, 0.06, d - 0.7, CLOTH[piece])}
          {box(0, 0.62, -d / 2 + 0.3, w - 0.4, 0.14, 0.3, '#fdfaf3')}
          {box(0, 0.6, -d / 2 + 0.04, w - 0.05, 1.2, 0.08, WOOD)}
        </>
      );
    case 'table_round':
      return (
        <>
          <mesh position={[0, 0.72, 0]}>
            <cylinderGeometry args={[Math.min(w, d) / 2 - 0.05, Math.min(w, d) / 2 - 0.05, 0.06, 20]} />
            <meshToonMaterial color={WOOD} />
          </mesh>
          {box(0, 0.36, 0, 0.12, 0.72, 0.12, DARK)}
        </>
      );
    case 'table_long':
    case 'workbench':
      return (
        <>
          {box(0, 0.74, 0, w - 0.05, 0.08, d - 0.05, piece === 'workbench' ? '#8d6748' : WOOD)}
          {legs(0.72)}
          {piece === 'workbench' ? box(-w / 4, 0.85, 0, 0.3, 0.14, 0.2, '#9aa3ad') : null}
          {piece === 'workbench' ? box(w / 4, 0.82, 0, 0.12, 0.08, 0.4, '#c55a3c') : null}
        </>
      );
    case 'chair':
    case 'stool':
    case 'armchair':
      return (
        <>
          {box(0, 0.42, 0, w * 0.6, 0.08, d * 0.6, piece === 'armchair' ? CLOTH.armchair : WOOD)}
          {piece !== 'stool' ? box(0, 0.75, -d * 0.27, w * 0.6, 0.6, 0.06, piece === 'armchair' ? CLOTH.armchair : WOOD) : null}
          {box(0, 0.2, 0, 0.08, 0.4, 0.08, DARK)}
        </>
      );
    case 'sofa':
      return (
        <>
          {box(0, 0.25, 0.05, w - 0.1, 0.4, d - 0.2, CLOTH.sofa)}
          {box(0, 0.6, -d / 2 + 0.15, w - 0.1, 0.6, 0.2, CLOTH.sofa)}
          {box(-w / 2 + 0.1, 0.45, 0, 0.18, 0.4, d - 0.15, '#d6ae49')}
          {box(w / 2 - 0.1, 0.45, 0, 0.18, 0.4, d - 0.15, '#d6ae49')}
        </>
      );
    case 'bookshelf':
      return (
        <>
          {box(0, 0.95, -0.05, w - 0.1, 1.9, d * 0.5, WOOD)}
          {[0.45, 0.95, 1.45].map((y, i) => box(0, y, d * 0.22, w - 0.25, 0.3, 0.05, ['#c55a3c', '#5a8fc5', '#6aa35f'][i], y))}
        </>
      );
    case 'dresser':
      return (
        <>
          {box(0, 0.45, 0, w - 0.1, 0.9, d * 0.6, WOOD)}
          {[0.25, 0.6].map((y) => box(0, y, d * 0.31, w - 0.3, 0.22, 0.03, '#c9a27b', y))}
        </>
      );
    case 'lamp_floor':
    case 'glowcap_lamp':
    case 'moon_lamp':
    case 'shell_lamp':
      return (
        <>
          {box(0, 0.03, 0, 0.3, 0.06, 0.3, DARK)}
          {box(0, 0.7, 0, 0.05, 1.3, 0.05, DARK)}
          {glow(1.45, 0.2, { lamp_floor: '#ffe7a8', glowcap_lamp: '#9fe8ff', moon_lamp: '#d8d6ff', shell_lamp: '#ffc9b8' }[piece] ?? '#fff')}
        </>
      );
    case 'plant_pot':
    case 'flower_vase':
      return (
        <>
          <mesh position={[0, 0.2, 0]}>
            <cylinderGeometry args={[0.18, 0.13, 0.4, 10]} />
            <meshToonMaterial color={piece === 'plant_pot' ? '#c9714f' : '#e8e2d4'} />
          </mesh>
          <mesh position={[0, 0.6, 0]}>
            <icosahedronGeometry args={[0.28, 0]} />
            <meshToonMaterial color={piece === 'plant_pot' ? '#5c9e5a' : '#f6d04d'} />
          </mesh>
        </>
      );
    case 'fruit_bowl':
      return (
        <>
          {box(0, 0.25, 0, 0.5, 0.5, 0.5, WOOD)}
          {['#d9483b', '#f29a38', '#c9d44a'].map((c, i) => (
            <mesh key={c} position={[(i - 1) * 0.12, 0.58, 0]}>
              <sphereGeometry args={[0.09, 8, 6]} />
              <meshToonMaterial color={c} />
            </mesh>
          ))}
        </>
      );
    case 'fish_tank':
      return (
        <>
          {box(0, 0.35, 0, w - 0.15, 0.7, d * 0.6, DARK)}
          <mesh position={[0, 1.0, 0]}>
            <boxGeometry args={[w - 0.2, 0.6, d * 0.55]} />
            <meshToonMaterial color="#7cc9e8" transparent opacity={0.6} />
          </mesh>
          {box(0.2, 1.0, 0, 0.15, 0.08, 0.04, '#f29a38')}
        </>
      );
    case 'fossil_display':
      return (
        <>
          {box(0, 0.5, 0, w - 0.1, 1, d * 0.6, WOOD)}
          {[-0.4, 0, 0.4].map((x) => box(x, 1.12, 0, 0.22, 0.22, 0.1, '#d8cbb0', x))}
        </>
      );
    case 'fireplace':
      return (
        <>
          {box(0, 0.6, -d * 0.1, w - 0.1, 1.2, d * 0.7, '#a9a49b')}
          {box(0, 0.4, d * 0.26, w * 0.5, 0.6, 0.02, '#2b2322')}
          {glow(0.3, 0.14, '#ff9a3c')}
        </>
      );
    case 'stove':
      return (
        <>
          {box(0, 0.45, 0, w - 0.1, 0.9, d * 0.7, '#e8e4dc')}
          {box(0, 0.91, 0, w - 0.2, 0.02, d * 0.6, '#2b2b2b')}
          {box(w / 4, 0.98, 0, 0.25, 0.14, 0.25, '#c87533')}
        </>
      );
    case 'rug_round':
      return (
        <mesh position={[0, 0.015, 0]}>
          <cylinderGeometry args={[Math.min(w, d) / 2 - 0.05, Math.min(w, d) / 2 - 0.05, 0.03, 28]} />
          <meshToonMaterial color="#e89aa8" />
        </mesh>
      );
    case 'rug_long':
      return box(0, 0.015, 0, w - 0.1, 0.03, d - 0.1, '#f2a65a');
    default:
      return box(0, 0.3, 0, w * 0.8, 0.6, d * 0.8, '#bbbbbb');
  }
}

/** Where a tile's centre is, in metres from the room's centre. */
export const tileCentre = (room: number, x: number) => (x + 0.5 - room / 2) * TILE;
/** The tile under a point, in metres from the room's centre. */
export const tileAt = (room: number, metres: number) => Math.floor(metres / TILE + room / 2);

function Avatar({ look, room }: { look: Look; room: number }) {
  const [figure, setFigure] = useState<Figure | null>(null);
  useEffect(() => {
    let gone = false;
    loadFigure(urlOf, { wave: false }).then(
      (loaded) => {
        if (gone) return;
        const rest = (name: string) => (loaded.root.getObjectByName(name) as Bone | undefined)?.quaternion.clone();
        loaded.mixer.clipAction(idleClip(rest)).setLoop(LoopRepeat, Infinity).play();
        setFigure(loaded);
      },
      () => undefined,
    );
    return () => {
      gone = true;
    };
  }, []);
  useEffect(() => {
    if (figure) dress(figure, look);
  }, [figure, look]);
  useFrame((_, dt) => figure?.mixer.update(Math.min(dt, 0.1)));
  return figure ? <primitive object={figure.root} scale={0.9} position={[room * TILE * 0.32, 0, (room * TILE) / 2 + 0.4]} /> : null;
}

/** Keeps the whole room in view: a narrow, tall screen moves the camera back. */
function Fit({ size }: { size: number }) {
  const camera = useThree((s) => s.camera);
  const aspect = useThree((s) => s.size.width / Math.max(1, s.size.height));
  useEffect(() => {
    const k = Math.max(1, 0.95 / aspect);
    camera.position.set(size * 0.95 * k, size * 1.25 * k, size * 1.25 * k);
    camera.lookAt(0, 0.2, 0.3);
  }, [camera, aspect, size]);
  return null;
}

export interface HouseSceneProps {
  room: number;
  layout: HouseLayout;
  catalog: CatalogPiece[];
  look?: Look;
  /** Shows the tiles, for decorating. */
  grid?: boolean;
  /** The placed piece that is selected, by index. */
  selected?: number;
  onTile?: (x: number, z: number) => void;
}

export function HouseScene({ room, layout, catalog, look, grid, selected = -1, onTile }: HouseSceneProps) {
  const size = room * TILE;
  const wall = WALLPAPER_COLOURS[layout.wallpaper] ?? WALLPAPER_COLOURS.cream;
  const floor = FLOOR_COLOURS[layout.floor] ?? FLOOR_COLOURS.oak;
  return (
    <Canvas flat dpr={[1, 2]} camera={{ position: [size * 0.95, size * 1.25, size * 1.25], fov: 40 }}>
      <Fit size={size} />
      <color attach="background" args={['#2a2f3d']} />
      <ambientLight intensity={1.5} />
      <directionalLight position={[3, 6, 4]} intensity={1.2} />
      <pointLight position={[0, 2.2, 0]} intensity={4} distance={8} color="#ffe2b0" />
      <group
        onClick={(e) => {
          e.stopPropagation();
          const x = tileAt(room, e.point.x);
          const z = tileAt(room, e.point.z);
          if (x >= 0 && z >= 0 && x < room && z < room) onTile?.(x, z);
        }}
      >
        <mesh position={[0, -0.05, 0]}>
          <boxGeometry args={[size, 0.1, size]} />
          <meshToonMaterial color={floor} />
        </mesh>
        {layout.pieces.map((p, i) => {
          const def = catalog.find((c) => c.key === p.piece);
          const tiles = footprint(catalog, room, p);
          if (!def || !tiles) return null;
          const odd = p.turn % 2 === 1;
          const [w, d] = odd ? [def.depth, def.width] : [def.width, def.depth];
          const cx = tileCentre(room, p.x) + ((w - 1) * TILE) / 2;
          const cz = tileCentre(room, p.z) + ((d - 1) * TILE) / 2;
          return (
            <group key={i} position={[cx, 0, cz]} rotation={[0, (-p.turn * Math.PI) / 2, 0]}>
              <Piece piece={p.piece} w={def.width * TILE} d={def.depth * TILE} />
              {i === selected ? (
                <mesh position={[0, 0.02, 0]}>
                  <boxGeometry args={[def.width * TILE + 0.06, 0.04, def.depth * TILE + 0.06]} />
                  <meshBasicMaterial color="#ffcf4a" transparent opacity={0.55} />
                </mesh>
              ) : null}
            </group>
          );
        })}
      </group>
      <mesh position={[0, WALL / 2, -size / 2 - 0.05]}>
        <boxGeometry args={[size + 0.2, WALL, 0.1]} />
        <meshToonMaterial color={wall} />
      </mesh>
      <mesh position={[-size / 2 - 0.05, WALL / 2, 0]}>
        <boxGeometry args={[0.1, WALL, size]} />
        <meshToonMaterial color={wall} />
      </mesh>
      {/* A window on the back wall and the door's frame at the front. */}
      <mesh position={[size * 0.2, WALL * 0.6, -size / 2]}>
        <boxGeometry args={[0.9, 0.7, 0.04]} />
        <meshBasicMaterial color="#bfe6f5" />
      </mesh>
      {grid ? <gridHelper args={[size, room, '#ffffff', '#ffffff']} position={[0, 0.02, 0]} /> : null}
      {look ? <Avatar look={look} room={room} /> : null}
    </Canvas>
  );
}
