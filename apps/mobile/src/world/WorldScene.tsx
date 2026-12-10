// The walkable world on the web (#159, #160): a small island drawn live with three.js, the avatar walking with the
// stick, a fixed-angle camera that follows it, and a creature that trails behind. Loaded lazily by WorldView.
import { Canvas, useFrame, useThree } from '@react-three/fiber';
import { useEffect, useMemo, useRef, useState, type MutableRefObject } from 'react';
import { Box3, Group, LoopRepeat, Vector3, type AnimationAction, type Bone, type Object3D } from 'three';
import { GLTFLoader } from 'three/addons/loaders/GLTFLoader.js';

import { dress, loadFigure, type Figure, type Look } from '../avatar3d/figure';
import { urlOf } from '../avatar3d/models';
import { nearPlace, type Building, type Place, type WorldMap } from './map';
import { ease, follow, step, type Vec } from './motion';
import { idleClip, walkClip } from './walk';

const MODELS: Record<Building, number | string | { uri: string }> = {
  house: require('../../assets/world/export/house.glb'),
  farm_house: require('../../assets/world/export/farm_house.glb'),
};
const FENCE: number | string | { uri: string } = require('../../assets/world/export/wooden_fence.glb');
const uri = (m: number | string | { uri: string }) => (typeof m === 'string' ? m : typeof m === 'number' ? String(m) : m.uri);

const SPEED = 3.2;
const CAMERA = new Vector3(0, 9.5, 8.5);

export interface SceneProps {
  map: WorldMap;
  look: Look;
  /** The stick, written by the screen and read every frame. */
  input: MutableRefObject<Vec>;
  /** The place in reach changed. */
  onNear: (place: Place | null) => void;
  /** Frames per second, about once a second. */
  onFps?: (fps: number) => void;
  /** "Reduce motion": the camera jumps instead of gliding and nobody bobs. */
  still?: boolean;
  /** The creature's colour. */
  creature: string;
}

function useModel(source: number | string | { uri: string }, height: number): Object3D | null {
  const [model, setModel] = useState<Object3D | null>(null);
  useEffect(() => {
    let gone = false;
    new GLTFLoader().loadAsync(uri(source)).then(
      (gltf) => {
        if (gone) return;
        const root = gltf.scene;
        const box = new Box3().setFromObject(root);
        const size = box.getSize(new Vector3());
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

function Building({ place }: { place: Place }) {
  const model = useModel(MODELS[place.model], 2.6);
  const copy = useMemo(() => model?.clone(true) ?? null, [model]);
  return copy ? <primitive object={copy} position={[place.at.x, 0, place.at.z]} rotation={[0, place.turn, 0]} /> : null;
}

function Fence({ at, turn }: { at: Vec; turn: number }) {
  const model = useModel(FENCE, 0.8);
  const copy = useMemo(() => model?.clone(true) ?? null, [model]);
  return copy ? <primitive object={copy} position={[at.x, 0, at.z]} rotation={[0, turn, 0]} /> : null;
}

function Tree({ at }: { at: Vec }) {
  return (
    <group position={[at.x, 0, at.z]}>
      <mesh position={[0, 0.5, 0]}>
        <cylinderGeometry args={[0.15, 0.2, 1, 6]} />
        <meshToonMaterial color="#8a5a3b" />
      </mesh>
      <mesh position={[0, 1.6, 0]}>
        <coneGeometry args={[0.9, 1.8, 7]} />
        <meshToonMaterial color="#5c9e5a" />
      </mesh>
    </group>
  );
}

function Island({ radius }: { radius: number }) {
  return (
    <>
      <mesh position={[0, -0.25, 0]}>
        <cylinderGeometry args={[radius + 0.6, radius + 1.2, 0.5, 28]} />
        <meshToonMaterial color="#e6d3a3" />
      </mesh>
      <mesh position={[0, 0.01, 0]} rotation={[-Math.PI / 2, 0, 0]}>
        <circleGeometry args={[radius, 28]} />
        <meshToonMaterial color="#9fd17f" />
      </mesh>
      <mesh position={[0, -0.35, 0]} rotation={[-Math.PI / 2, 0, 0]}>
        <circleGeometry args={[60, 32]} />
        <meshToonMaterial color="#7cc4e4" />
      </mesh>
    </>
  );
}

/** The avatar, the creature and the camera, moved every frame. */
function Walker({ map, look, input, onNear, onFps, still, creature }: SceneProps) {
  const camera = useThree((s) => s.camera);
  const avatar = useRef<Group>(null);
  const pet = useRef<Group>(null);
  const state = useRef({ at: map.start, heading: Math.PI, petAt: { x: map.start.x + 1, z: map.start.z + 1 }, near: null as Place | null, t: 0 });
  const frames = useRef<number[]>([]);
  const [figure, setFigure] = useState<Figure | null>(null);
  const actions = useRef<{ walk: AnimationAction; idle: AnimationAction } | null>(null);

  useEffect(() => {
    let gone = false;
    loadFigure(urlOf, { wave: false }).then(
      (loaded) => {
        if (gone) return;
        const rest = (name: string) => (loaded.root.getObjectByName(name) as Bone | undefined)?.quaternion.clone();
        const walk = loaded.mixer.clipAction(walkClip(rest));
        const idle = loaded.mixer.clipAction(idleClip(rest));
        walk.setLoop(LoopRepeat, Infinity);
        idle.setLoop(LoopRepeat, Infinity).play();
        actions.current = { walk, idle };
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

  useFrame((_, raw) => {
    const dt = Math.min(raw, 0.1);
    const s = state.current;
    const next = step(s.at, s.heading, input.current, dt, SPEED, map.radius - 0.4);
    s.at = next.at;
    s.heading = next.heading;
    s.t += dt;
    const a = actions.current;
    if (a) {
      const walking = next.moving && !still;
      if (walking !== a.walk.isRunning()) {
        if (walking) a.walk.reset().fadeIn(0.15).play();
        else a.walk.fadeOut(0.2);
      }
      a.walk.timeScale = Math.max(0.5, Math.hypot(input.current.x, input.current.z)) * 1.2;
    }
    if (figure && !still) figure.mixer.update(dt);
    if (avatar.current) {
      avatar.current.position.set(s.at.x, next.moving && !still ? Math.abs(Math.sin(s.t * 9)) * 0.05 : 0, s.at.z);
      avatar.current.rotation.y = s.heading;
    }
    // The creature trails a little behind and hops while it catches up.
    const target = follow(s.petAt, s.at, 1.1);
    const moved = Math.hypot(target.x - s.petAt.x, target.z - s.petAt.z) > 0.01;
    s.petAt = { x: ease(s.petAt.x, target.x, 6, dt), z: ease(s.petAt.z, target.z, 6, dt) };
    if (pet.current) {
      pet.current.position.set(s.petAt.x, moved && !still ? Math.abs(Math.sin(s.t * 12)) * 0.15 : 0, s.petAt.z);
      pet.current.rotation.y = Math.atan2(s.at.x - s.petAt.x, s.at.z - s.petAt.z);
    }
    // A fixed angle that follows, as in a village game: no turning, so the stick always means the same direction.
    const goal = new Vector3(s.at.x + CAMERA.x, CAMERA.y, s.at.z + CAMERA.z);
    if (still) camera.position.copy(goal);
    else camera.position.set(ease(camera.position.x, goal.x, 4, dt), ease(camera.position.y, goal.y, 4, dt), ease(camera.position.z, goal.z, 4, dt));
    camera.lookAt(s.at.x, 0.8, s.at.z);

    const near = nearPlace(map, s.at);
    if (near !== s.near) {
      s.near = near;
      onNear(near);
    }
    if (onFps) {
      frames.current.push(raw);
      const total = frames.current.reduce((x, y) => x + y, 0);
      if (total >= 1) {
        onFps(Math.round(frames.current.length / total));
        frames.current = [];
      }
    }
  });

  return (
    <>
      <group ref={avatar}>{figure ? <primitive object={figure.root} scale={0.9} /> : null}</group>
      <group ref={pet}>
        <mesh position={[0, 0.35, 0]}>
          <icosahedronGeometry args={[0.35, 1]} />
          <meshToonMaterial color={creature} />
        </mesh>
        <mesh position={[0.15, 0.75, 0]}>
          <coneGeometry args={[0.09, 0.25, 5]} />
          <meshToonMaterial color={creature} />
        </mesh>
        <mesh position={[-0.15, 0.75, 0]}>
          <coneGeometry args={[0.09, 0.25, 5]} />
          <meshToonMaterial color={creature} />
        </mesh>
        <mesh position={[0.12, 0.42, 0.3]}>
          <sphereGeometry args={[0.05, 6, 6]} />
          <meshBasicMaterial color="#222" />
        </mesh>
        <mesh position={[-0.12, 0.42, 0.3]}>
          <sphereGeometry args={[0.05, 6, 6]} />
          <meshBasicMaterial color="#222" />
        </mesh>
      </group>
    </>
  );
}

export function WorldScene(props: SceneProps) {
  const { map } = props;
  return (
    <Canvas flat dpr={[1, 2]} camera={{ position: [0, 7.5, 11], fov: 40 }}>
      <color attach="background" args={['#bfe6f5']} />
      <ambientLight intensity={1.6} />
      <directionalLight position={[4, 8, 5]} intensity={1.5} />
      <Island radius={map.radius} />
      {map.places.map((p) => (
        <Building key={p.key} place={p} />
      ))}
      {map.trees.map((t, i) => (
        <Tree key={i} at={t} />
      ))}
      {map.fences.map((f, i) => (
        <Fence key={i} at={f.at} turn={f.turn} />
      ))}
      <Walker {...props} />
    </Canvas>
  );
}
