// The battle arena in 3D (#262): the dungeon's gate behind a round of ground, the foe at the back, the person's
// creature in front, both as their animated models. Every event of a turn plays an attack: a strike lunges and
// hits with sparks, a burst throws an orb of the attacker's element that bursts on the target, a brace raises a
// shield, a heart lifts hearts and heals, a faint topples the creature, and a new one is sent in with a puff.

import { Canvas, useFrame, useThree } from '@react-three/fiber';
import { useEffect, useLayoutEffect, useMemo, useRef, useState } from 'react';
import {
  AdditiveBlending,
  Color,
  DoubleSide,
  Group,
  IcosahedronGeometry,
  Mesh,
  MeshBasicMaterial,
  OctahedronGeometry,
  PerspectiveCamera,
  RingGeometry,
  Shape,
  ShapeGeometry,
  SphereGeometry,
  Vector3,
  type Object3D,
} from 'three';

import { creatureAnimator, loadCreature } from '../creatures3d/load';
import type { BattleEvent } from '../features/battle';
import { ELEMENT_COLOR } from '../ui/ElementIcon';
import { placed, worldModel } from '../world/models';
import type { ArenaFighter, BattleStageProps } from './stage.types';

/** Sky, ground and light of each dungeon's arena. */
const ARENAS: Record<string, { sky: string; ground: string; rim: string; light: string }> = {
  mossy_burrow: { sky: '#1f3b2a', ground: '#5d7c3a', rim: '#3f5f2a', light: '#d8f5b0' },
  tide_cave: { sky: '#0f2a44', ground: '#3d7f94', rim: '#2a5d70', light: '#bfeaff' },
  ember_hollow: { sky: '#3a140c', ground: '#7a3a1c', rim: '#4f2412', light: '#ffc48a' },
  sky_spire: { sky: '#2b3a67', ground: '#9aa8d4', rim: '#6f7cad', light: '#ffffff' },
  night_garden: { sky: '#120d26', ground: '#3f2f5c', rim: '#2a1f40', light: '#e5d4ff' },
};
const PLAIN = { sky: '#20232a', ground: '#596273', rim: '#3c4350', light: '#ffffff' };

/** Where each side stands, and which way it faces: the foe at the back right, the person in front on the left. */
const SPOTS = [new Vector3(-1.35, 0, 1.5), new Vector3(1.35, 0, -1.6)];
const HEIGHT = 1.15;

const elementColor = (element: string) => ELEMENT_COLOR[element as keyof typeof ELEMENT_COLOR] ?? ELEMENT_COLOR.unknown;

type SceneProps = BattleStageProps & { onReady: () => void };

export function BattleScene({ dungeon, you, foe, event, still, onReady }: SceneProps) {
  const arena = ARENAS[dungeon] ?? PLAIN;
  return (
    <Canvas flat camera={{ position: [0.2, 2.6, 6.4], fov: 40 }} style={{ position: 'absolute', inset: 0 }}>
      <CameraRig />
      <color attach="background" args={[arena.sky]} />
      <fog attach="fog" args={[arena.sky, 9, 26]} />
      <ambientLight intensity={1.1} />
      <hemisphereLight args={[arena.light, arena.rim, 0.9]} />
      <directionalLight position={[3, 5, 4]} intensity={1.6} />
      <Arena dungeon={dungeon} ground={arena.ground} rim={arena.rim} />
      <Fighters you={you} foe={foe} event={event} still={still} onReady={onReady} />
    </Canvas>
  );
}

/**
 * Frames both creatures for the screen's shape. A tall phone screen looks over
 * the person's shoulder, so the foe sits high and the person's creature low,
 * under the cards that the battle screen draws over the arena.
 */
function CameraRig() {
  const { camera, size } = useThree();
  useLayoutEffect(() => {
    const cam = camera as PerspectiveCamera;
    if (size.width / size.height < 0.8) {
      cam.position.set(-1.5, 3.9, 8.4);
      cam.fov = 46;
      cam.updateProjectionMatrix();
      cam.lookAt(0.05, 0.75, -0.4);
    } else {
      cam.position.set(0.2, 2.6, 6.4);
      cam.fov = 40;
      cam.updateProjectionMatrix();
      cam.lookAt(0, 0.55, -0.2);
    }
  }, [camera, size.width, size.height]);
  return null;
}

/** The ground, two rings where the creatures stand, and the dungeon's gate looming behind. */
function Arena({ dungeon, ground, rim }: { dungeon: string; ground: string; rim: string }) {
  const [gate, setGate] = useState<Object3D | null>(null);
  useEffect(() => {
    let gone = false;
    worldModel(dungeon)?.then(
      (m) => !gone && setGate(placed(m, { height: 5.5 })),
      () => undefined,
    );
    return () => {
      gone = true;
    };
  }, [dungeon]);
  return (
    <>
      <mesh rotation={[-Math.PI / 2, 0, 0]} position={[0, -0.01, 0]}>
        <circleGeometry args={[14, 48]} />
        <meshToonMaterial color={ground} />
      </mesh>
      {SPOTS.map((p, i) => (
        <mesh key={i} rotation={[-Math.PI / 2, 0, 0]} position={[p.x, 0.005, p.z]}>
          <ringGeometry args={[0.75, 0.95, 40]} />
          <meshBasicMaterial color={rim} transparent opacity={0.8} />
        </mesh>
      ))}
      {gate ? <primitive object={gate} position={[2.2, 0, -10]} rotation={[0, -0.35, 0]} /> : null}
    </>
  );
}

/** A creature's model on its spot, swapped when another is sent in. */
function useFighter(fighter: ArenaFighter): Group | null {
  const [model, setModel] = useState<Group | null>(null);
  useEffect(() => {
    let gone = false;
    loadCreature(fighter.species, HEIGHT * (fighter.boss ? 1.35 : 1)).then(
      (m) => {
        if (gone || !m) return;
        setModel(m);
      },
      () => undefined,
    );
    return () => {
      gone = true;
    };
  }, [fighter.species, fighter.boss]);
  useEffect(() => () => creatureAnimator(model)?.dispose(), [model]);
  return model;
}

/** What a side's creature is doing now, advanced every frame. */
interface Pose {
  /** Seconds since the move started; null when standing. */
  t: number | null;
  move: 'lunge' | 'cast' | 'hit' | 'brace' | 'heal' | 'faint' | 'enter' | null;
  /** Scale and tilt from fainting, kept until the next creature is sent in. */
  down: number;
}

function Fighters({ you, foe, event, still, onReady }: { you: ArenaFighter; foe: ArenaFighter; event: BattleStageProps['event']; still: boolean; onReady: () => void }) {
  const mine = useFighter(you);
  const theirs = useFighter(foe);
  const holders = [useRef<Group>(null), useRef<Group>(null)];
  const poses = useRef<Pose[]>([
    { t: null, move: null, down: you.down ? 1 : 0 },
    { t: null, move: null, down: foe.down ? 1 : 0 },
  ]);
  const effects = useRef<Group>(null);
  const live = useRef<Effect[]>([]);
  const ready = useRef(false);

  useEffect(() => {
    if (!ready.current && mine && theirs) {
      ready.current = true;
      onReady();
    }
  }, [mine, theirs, onReady]);

  // A creature sent in stands up again. Fainting itself plays from the faint event.
  useEffect(() => {
    poses.current[0].down = you.down ? 1 : 0;
  }, [you.species]);
  useEffect(() => {
    poses.current[1].down = foe.down ? 1 : 0;
  }, [foe.species]);

  // Each new event starts its moves and effects once.
  const played = useRef<number | null>(null);
  useEffect(() => {
    if (!event || played.current === event.at) return;
    played.current = event.at;
    if (still) return;
    const e = event.event;
    const side = e.side;
    const other = 1 - side;
    const start = (s: number, move: Pose['move']) => (poses.current[s] = { ...poses.current[s], t: 0, move });
    const actor = side === 0 ? you : foe;
    const color = elementColor(actor.element);
    const models = [mine, theirs];
    const jump = () => creatureAnimator(models[side])?.jump();
    switch (e.kind) {
      case 'strike':
        start(side, 'lunge');
        jump();
        if (e.target !== null) later(live.current, 0.22, () => hit(other, e, '#fff6c2'));
        break;
      case 'burst':
        start(side, 'cast');
        jump();
        live.current.push(orb(SPOTS[side], SPOTS[other], color, e.effect === 'strong'));
        if (e.target !== null) later(live.current, 0.42, () => hit(other, e, color));
        break;
      case 'brace':
        start(side, 'brace');
        live.current.push(shield(SPOTS[side], e.braced || e.kind === 'brace' ? '#8fd3ff' : '#cccccc'));
        break;
      case 'heart':
        start(side, 'heal');
        live.current.push(hearts(SPOTS[side]));
        break;
      case 'faint':
        start(side, 'faint');
        break;
      case 'swap':
      case 'send_in':
        poses.current[side].down = 0;
        start(side, 'enter');
        live.current.push(puff(SPOTS[side]));
        break;
    }

    function hit(target: number, ev: BattleEvent, tint: string) {
      if (ev.damage <= 0) return;
      start(target, 'hit');
      live.current.push(sparks(SPOTS[target], tint, ev.effect === 'strong' ? 26 : ev.effect === 'weak' ? 8 : 16));
      if (ev.braced) live.current.push(shield(SPOTS[target], '#8fd3ff'));
    }
  }, [event, still, you, foe, mine, theirs]);

  useFrame((_, raw) => {
    const dt = Math.min(raw, 0.1);
    [mine, theirs].forEach((model, side) => {
      const holder = holders[side].current;
      if (!holder) return;
      const pose = poses.current[side];
      const home = SPOTS[side];
      const towards = SPOTS[1 - side].clone().sub(home).setY(0).normalize();
      holder.rotation.set(0, Math.atan2(towards.x, towards.z), 0);
      let forward = 0;
      let lift = 0;
      let shake = 0;
      let squash = 1;
      if (pose.t !== null && !still) {
        pose.t += dt;
        const t = pose.t;
        switch (pose.move) {
          case 'lunge': {
            // Out fast, a beat at the target, back slower.
            const k = t < 0.2 ? t / 0.2 : t < 0.3 ? 1 : Math.max(0, 1 - (t - 0.3) / 0.25);
            forward = 1.6 * easeOut(k);
            if (t > 0.55) pose.t = null;
            break;
          }
          case 'cast':
            lift = Math.sin(Math.min(1, t / 0.35) * Math.PI) * 0.35;
            squash = 1 + Math.sin(Math.min(1, t / 0.35) * Math.PI) * 0.08;
            if (t > 0.45) pose.t = null;
            break;
          case 'hit':
            shake = Math.sin(t * 60) * 0.09 * Math.max(0, 1 - t / 0.35);
            forward = -0.35 * Math.sin(Math.min(1, t / 0.35) * Math.PI);
            if (t > 0.4) pose.t = null;
            break;
          case 'brace':
            squash = 1 - Math.sin(Math.min(1, t / 0.4) * Math.PI) * 0.1;
            if (t > 0.45) pose.t = null;
            break;
          case 'heal':
            lift = Math.abs(Math.sin(t * 9)) * 0.12 * Math.max(0, 1 - t / 0.5);
            if (t > 0.5) pose.t = null;
            break;
          case 'faint':
            pose.down = Math.min(1, t / 0.5);
            if (t > 0.5) pose.t = null;
            break;
          case 'enter':
            squash = easeOut(Math.min(1, t / 0.35));
            lift = (1 - squash) * 0.6;
            if (t > 0.35) pose.t = null;
            break;
        }
      }
      holder.position.set(home.x + towards.x * forward + shake, lift, home.z + towards.z * forward);
      const down = pose.down;
      holder.scale.setScalar(Math.max(0.001, squash * (1 - down * 0.35)));
      holder.rotation.z = down * (side === 0 ? 1.2 : -1.2);
      if (model) {
        model.traverse((o) => {
          const mesh = o as Mesh;
          const material = mesh.isMesh ? (mesh.material as MeshBasicMaterial) : null;
          if (!material) return;
          // A red flash while hit, fading out while fainting.
          const flash = pose.move === 'hit' && pose.t !== null ? Math.max(0, 1 - pose.t / 0.3) : 0;
          if ('emissive' in material) (material as unknown as { emissive: Color }).emissive.setRGB(flash * 0.7, 0, 0);
          material.opacity = 1 - down * 0.7;
        });
        if (!still) creatureAnimator(model)?.update(dt);
      }
    });

    // Effects: each moves itself and says when it is done.
    const group = effects.current;
    if (!group) return;
    live.current = live.current.filter((fx) => {
      if (!fx.object.parent && fx.object !== group) group.add(fx.object);
      fx.t += dt;
      const done = fx.step(fx.t, dt);
      if (done) {
        group.remove(fx.object);
        fx.dispose();
      }
      return !done;
    });
  });

  // Each model gets its own materials, so a flash on one does not light the other.
  const own = useMemo(() => {
    for (const model of [mine, theirs]) {
      model?.traverse((o) => {
        const mesh = o as Mesh;
        if (mesh.isMesh && !mesh.userData.ownMaterial) {
          const material = (mesh.material as MeshBasicMaterial).clone();
          material.transparent = true;
          mesh.material = material;
          mesh.userData.ownMaterial = true;
        }
      });
    }
    return true;
  }, [mine, theirs]);

  return (
    <>
      <group ref={holders[0]}>{mine && own ? <primitive object={mine} /> : null}</group>
      <group ref={holders[1]}>{theirs && own ? <primitive object={theirs} /> : null}</group>
      <group ref={effects} />
    </>
  );
}

// ---------------------------------------------------------------- effects

interface Effect {
  object: Object3D;
  t: number;
  /** Moves the effect to `t` seconds; true once it is over. */
  step: (t: number, dt: number) => boolean;
  dispose: () => void;
}

const easeOut = (k: number) => 1 - (1 - k) * (1 - k);
const glow = (color: string, opacity = 1) => new MeshBasicMaterial({ color, transparent: true, opacity, blending: AdditiveBlending, depthWrite: false });
const CHEST = 0.55;

/** Runs `then` after `delay` seconds, in step with the effects. */
function later(list: Effect[], delay: number, then: () => void) {
  let fired = false;
  list.push({
    object: new Group(),
    t: 0,
    step: (t) => {
      if (!fired && t >= delay) {
        fired = true;
        then();
      }
      return fired;
    },
    dispose: () => undefined,
  });
}

/** A glowing orb of the element flying in an arc from one creature to the other, with a trail. */
function orb(from: Vector3, to: Vector3, color: string, strong: boolean): Effect {
  const group = new Group();
  const size = strong ? 0.24 : 0.18;
  const core = new Mesh(new SphereGeometry(size, 16, 12), glow('#ffffff', 0.95));
  const halo = new Mesh(new SphereGeometry(size * 1.8, 16, 12), glow(color, 0.55));
  group.add(core, halo);
  const trail: Mesh[] = [];
  for (let i = 0; i < 6; i++) {
    const bit = new Mesh(new SphereGeometry(size * (0.9 - i * 0.12), 10, 8), glow(color, 0.4 - i * 0.05));
    trail.push(bit);
    group.add(bit);
  }
  const at = (k: number) => new Vector3().lerpVectors(from, to, k).setY(CHEST + Math.sin(k * Math.PI) * 0.9);
  const SPAN = 0.42;
  return {
    object: group,
    t: 0,
    step: (t) => {
      const k = Math.min(1, t / SPAN);
      core.position.copy(at(k));
      halo.position.copy(core.position);
      halo.scale.setScalar(1 + Math.sin(t * 30) * 0.12);
      trail.forEach((bit, i) => bit.position.copy(at(Math.max(0, k - (i + 1) * 0.05))));
      return t >= SPAN;
    },
    dispose: () => group.traverse((o) => disposeMesh(o)),
  };
}

/** Sparks flying out from a hit creature, and a ring that widens on the ground. */
function sparks(at: Vector3, color: string, count: number): Effect {
  const group = new Group();
  const geometry = new OctahedronGeometry(0.06, 0);
  const bits = Array.from({ length: count }, (_, i) => {
    const mesh = new Mesh(geometry, glow(i % 3 === 0 ? '#ffffff' : color));
    const a = (i / count) * Math.PI * 2 + Math.random() * 0.4;
    const up = 0.8 + Math.random() * 1.6;
    const speed = 1.6 + Math.random() * 1.8;
    mesh.position.set(at.x, CHEST, at.z);
    group.add(mesh);
    return { mesh, v: new Vector3(Math.cos(a) * speed, up, Math.sin(a) * speed) };
  });
  const flash = new Mesh(new SphereGeometry(0.45, 16, 12), glow(color, 0.8));
  flash.position.set(at.x, CHEST, at.z);
  const ring = new Mesh(new RingGeometry(0.2, 0.35, 32), glow(color, 0.9));
  (ring.material as MeshBasicMaterial).side = DoubleSide;
  ring.rotation.x = -Math.PI / 2;
  ring.position.set(at.x, 0.03, at.z);
  group.add(flash, ring);
  const SPAN = 0.6;
  return {
    object: group,
    t: 0,
    step: (t, dt) => {
      const k = t / SPAN;
      for (const b of bits) {
        b.v.y -= 6 * dt;
        b.mesh.position.addScaledVector(b.v, dt);
        b.mesh.rotation.x += dt * 8;
        (b.mesh.material as MeshBasicMaterial).opacity = Math.max(0, 1 - k);
      }
      flash.scale.setScalar(1 + k * 1.5);
      (flash.material as MeshBasicMaterial).opacity = Math.max(0, 0.8 * (1 - k * 2.5));
      ring.scale.setScalar(1 + k * 5);
      (ring.material as MeshBasicMaterial).opacity = Math.max(0, 0.9 * (1 - k));
      return t >= SPAN;
    },
    dispose: () => group.traverse((o) => disposeMesh(o)),
  };
}

/** A bubble of light around a bracing creature that swells, shimmers and fades. */
function shield(at: Vector3, color: string): Effect {
  const group = new Group();
  const bubble = new Mesh(new IcosahedronGeometry(0.95, 2), glow(color, 0.35));
  const edge = new Mesh(new IcosahedronGeometry(0.98, 1), new MeshBasicMaterial({ color, wireframe: true, transparent: true, opacity: 0.6, blending: AdditiveBlending, depthWrite: false }));
  group.add(bubble, edge);
  group.position.set(at.x, CHEST, at.z);
  const SPAN = 0.9;
  return {
    object: group,
    t: 0,
    step: (t) => {
      const k = t / SPAN;
      const s = easeOut(Math.min(1, t / 0.2)) * (1 + Math.sin(t * 14) * 0.03);
      group.scale.setScalar(s);
      edge.rotation.y = t * 1.5;
      (bubble.material as MeshBasicMaterial).opacity = 0.35 * (1 - Math.max(0, k - 0.6) / 0.4);
      (edge.material as MeshBasicMaterial).opacity = 0.6 * (1 - Math.max(0, k - 0.6) / 0.4);
      return t >= SPAN;
    },
    dispose: () => group.traverse((o) => disposeMesh(o)),
  };
}

let heartShape: ShapeGeometry | null = null;
function heartGeometry(): ShapeGeometry {
  if (!heartShape) {
    const s = new Shape();
    s.moveTo(0, -0.1);
    s.bezierCurveTo(-0.14, 0.0, -0.12, 0.12, 0, 0.06);
    s.bezierCurveTo(0.12, 0.12, 0.14, 0.0, 0, -0.1);
    heartShape = new ShapeGeometry(s);
  }
  return heartShape;
}

/** Hearts rising around a creature that heals, and a soft green glow at its feet. */
function hearts(at: Vector3): Effect {
  const group = new Group();
  const bits = Array.from({ length: 9 }, (_, i) => {
    const mesh = new Mesh(heartGeometry(), glow(i % 2 ? '#ff8fb3' : '#9ff0a8'));
    (mesh.material as MeshBasicMaterial).side = DoubleSide;
    const a = (i / 9) * Math.PI * 2;
    mesh.position.set(at.x + Math.cos(a) * 0.6, 0.2 + (i % 3) * 0.2, at.z + Math.sin(a) * 0.6);
    mesh.scale.setScalar(1.6);
    group.add(mesh);
    return { mesh, a, delay: (i % 3) * 0.08 };
  });
  const pool = new Mesh(new RingGeometry(0.1, 0.9, 32), glow('#7dff9a', 0.5));
  pool.rotation.x = -Math.PI / 2;
  pool.position.set(at.x, 0.03, at.z);
  group.add(pool);
  const SPAN = 1;
  return {
    object: group,
    t: 0,
    step: (t, dt) => {
      for (const b of bits) {
        const k = Math.max(0, t - b.delay);
        b.mesh.position.y += dt * 1.3;
        b.mesh.position.x = at.x + Math.cos(b.a + k * 2) * 0.6;
        b.mesh.position.z = at.z + Math.sin(b.a + k * 2) * 0.6;
        b.mesh.lookAt(b.mesh.position.x, b.mesh.position.y, b.mesh.position.z + 1);
        (b.mesh.material as MeshBasicMaterial).opacity = Math.max(0, 1 - t / SPAN);
      }
      (pool.material as MeshBasicMaterial).opacity = 0.5 * Math.max(0, 1 - t / SPAN);
      return t >= SPAN;
    },
    dispose: () => group.traverse((o) => disposeMesh(o, heartShape)),
  };
}

/** A white puff where a creature is sent in. */
function puff(at: Vector3): Effect {
  const group = new Group();
  const geometry = new SphereGeometry(0.22, 10, 8);
  const bits = Array.from({ length: 10 }, (_, i) => {
    const mesh = new Mesh(geometry, glow('#ffffff', 0.8));
    const a = (i / 10) * Math.PI * 2;
    mesh.position.set(at.x, 0.3, at.z);
    group.add(mesh);
    return { mesh, v: new Vector3(Math.cos(a), 0.6, Math.sin(a)) };
  });
  const SPAN = 0.5;
  return {
    object: group,
    t: 0,
    step: (t, dt) => {
      for (const b of bits) {
        b.mesh.position.addScaledVector(b.v, dt * 2.2);
        b.mesh.scale.setScalar(1 + t * 3);
        (b.mesh.material as MeshBasicMaterial).opacity = Math.max(0, 0.8 * (1 - t / SPAN));
      }
      return t >= SPAN;
    },
    dispose: () => group.traverse((o) => disposeMesh(o)),
  };
}

function disposeMesh(o: Object3D, keep: unknown = null) {
  const mesh = o as Mesh;
  if (!mesh.isMesh) return;
  if (mesh.geometry !== keep) mesh.geometry.dispose();
  (mesh.material as MeshBasicMaterial).dispose();
}
