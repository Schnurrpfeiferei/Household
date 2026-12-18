// The town's decorations (#314): every piece a person placed, drawn with its Tripo model at its spot on the ground,
// and, while decorating, a ring under the selected one. Nothing is drawn until a model has loaded: the loading
// screen covers the island until then.
import { useEffect, useState } from 'react';
import type { Object3D } from 'three';

import { townSize, townTurn, type TownPiece } from '../features/town';
import { groundAt, type WorldMap } from './map';
import { placed, shadowed, worldModel } from './models';

/** One decoration's model, fitted to its size and turned. */
function Piece({ map, piece }: { map: WorldMap; piece: TownPiece }) {
  const [model, setModel] = useState<Object3D | null>(null);
  const size = townSize(piece.piece);
  useEffect(() => {
    let gone = false;
    worldModel(piece.piece)?.then(
      (m) => !gone && setModel(shadowed(placed(m, { width: size.width, depth: size.width, height: size.height }))),
      () => undefined,
    );
    return () => {
      gone = true;
    };
  }, [piece.piece, size.width, size.height]);
  if (!model) return null;
  return <primitive object={model} position={[piece.x, groundAt(map, piece) - 0.02, piece.z]} rotation={[0, townTurn(piece.turn), 0]} />;
}

/** A soft ring on the ground: yellow under the selected piece. */
function Ring({ map, piece }: { map: WorldMap; piece: TownPiece }) {
  const r = Math.max(townSize(piece.piece).radius, 0.5) + 0.35;
  return (
    <mesh position={[piece.x, groundAt(map, piece) + 0.06, piece.z]} rotation={[-Math.PI / 2, 0, 0]}>
      <ringGeometry args={[r, r + 0.18, 32]} />
      <meshBasicMaterial color="#ffcf4a" transparent opacity={0.9} />
    </mesh>
  );
}

export function Town({ map, pieces, selected = -1 }: { map: WorldMap; pieces: TownPiece[]; selected?: number }) {
  return (
    <>
      {pieces.map((p, i) => (
        // The key holds the spot, so a moved piece is placed again rather than reused at the old one.
        <Piece key={`${i}-${p.piece}-${p.x}-${p.z}-${p.turn}`} map={map} piece={p} />
      ))}
      {selected >= 0 && pieces[selected] ? <Ring map={map} piece={pieces[selected]} /> : null}
    </>
  );
}
