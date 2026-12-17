// The walkable world on the web (#159, #160, #254): the large island drawn live with three.js, the avatar walking with
// the stick and around what is in the way, a fixed-angle camera that follows it, and a creature that trails behind.
// Loaded lazily by WorldView.
import { Canvas, useFrame, useThree } from '@react-three/fiber';
import { useEffect, useMemo, useRef, useState, type MutableRefObject } from 'react';
import { AnimationMixer, Box3, Group, LoopRepeat, PerspectiveCamera, Vector3, type AnimationAction, type Bone, type Object3D } from 'three';
import { GLTFLoader } from 'three/addons/loaders/GLTFLoader.js';

import { dress, loadFigure, type Figure, type Look } from '../avatar3d/figure';
import { urlOf } from '../avatar3d/models';
import { creatureAnimator, loadCreature } from '../creatures3d/load';
import { Landmarks, uri, useWorldModel } from './Landmarks';
import { fishingSpot, nearSpot, waterNear, type Spot } from './gather';
import { nearPlace, regionAt, samePlace, standAt, type Place, type RegionKey, type WorldMap } from './map';
import { ease, follow, skyAt, step, towards, type Vec } from './motion';
import { Props } from './Props';
import { island, slide } from './scatter';
import { Terrain } from './Terrain';
import { idleClip, walkClip } from './walk';

const CHESTS: Record<string, number | string | { uri: string }> = {
  cloth: require('../../assets/chest/export/chest_cloth.glb'),
  creature: require('../../assets/chest/export/chest_creature.glb'),
  utility: require('../../assets/chest/export/chest_utility.glb'),
};
/** The model of a chest kind: the kind's family by its name, the creature chest otherwise. */
export const chestModel = (kind: string) => CHESTS[Object.keys(CHESTS).find((k) => kind.includes(k)) ?? 'creature'];

const SPEED = 4.2;
const CAMERA = new Vector3(0, 13, 9);

export interface SceneProps {
  map: WorldMap;
  look: Look;
  /** The stick, written by the screen and read every frame. */
  input: MutableRefObject<Vec>;
  /** The place in reach changed. */
  onNear: (place: Place | null) => void;
  /** The avatar walked into another region. */
  onRegion?: (region: RegionKey) => void;
  /** Frames per second, about once a second. */
  onFps?: (fps: number) => void;
  /** "Reduce motion": the camera jumps instead of gliding and nobody bobs. */
  still?: boolean;
  /** The creature's colour, for a companion without a model. */
  creature: string;
  /** The companion's species; drawn as its 3D model when it has one. */
  companion?: string | null;
  /** The hour of the day, for the light. */
  hour: number;
  /** Battery saver: 30 frames a second and no extra pixels. */
  saver?: boolean;
  /** The kind of a chest that waits to be opened, shown in the village. */
  chest?: string | null;
  /** Development only: looks down on the whole island from high above. */
  aerial?: boolean;
  /** How many plots after the person's own have a household member's house. */
  neighbours?: number;
  /** Today's gathering spots and the ones already used. */
  spots?: Spot[];
  picked?: ReadonlySet<string>;
}

/** An earned chest, idling until it is opened. */
function Chest({ kind, at, y, still }: { kind: string; at: Vec; y: number; still?: boolean }) {
  const [model, setModel] = useState<{ root: Object3D; mixer: AnimationMixer } | null>(null);
  useEffect(() => {
    let gone = false;
    new GLTFLoader().loadAsync(uri(chestModel(kind))).then(
      (gltf) => {
        if (gone) return;
        const root = gltf.scene;
        const size = new Box3().setFromObject(root).getSize(new Vector3());
        root.scale.setScalar(0.8 / Math.max(size.y, 0.001));
        const mixer = new AnimationMixer(root);
        const idle = gltf.animations.find((a) => a.name === 'Idle');
        if (idle) mixer.clipAction(idle).play();
        setModel({ root, mixer });
      },
      () => undefined,
    );
    return () => {
      gone = true;
    };
  }, [kind]);
  useFrame((_, dt) => {
    if (model && !still) model.mixer.update(Math.min(dt, 0.1));
  });
  return model ? <primitive object={model.root} position={[at.x, y, at.z]} rotation={[0, -0.4, 0]} /> : null;
}

/** The avatar, the creature and the camera, moved every frame. */
function Walker({ map, look, input, onNear, onRegion, onFps, still, creature, companion = null, chest, aerial, spots = [], picked = NONE, neighbours = 0, target }: SceneProps & { target: MutableRefObject<Vec | null> }) {
  const camera = useThree((s) => s.camera);
  const avatar = useRef<Group>(null);
  const pet = useRef<Group>(null);
  const state = useRef({ at: map.start, heading: 0, petAt: { x: map.start.x + 1, z: map.start.z + 1 }, near: null as Place | null, region: null as RegionKey | null, t: 0, petWalking: false });
  const { solid } = island(map);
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

  // The companion's model, about knee high to the avatar; the coloured shapes stand in until then.
  const [petModel, setPetModel] = useState<Group | null>(null);
  useEffect(() => {
    let gone = false;
    setPetModel(null);
    if (companion)
      loadCreature(companion, 0.7).then(
        (loaded) => !gone && setPetModel(loaded),
        () => undefined,
      );
    return () => {
      gone = true;
    };
  }, [companion]);
  useEffect(() => {
    // A new model starts standing; its clips stop when it goes.
    state.current.petWalking = false;
    return () => creatureAnimator(petModel)?.dispose();
  }, [petModel]);

  // Development builds on the web: a way for scripted checks to jump somewhere on the island.
  useEffect(() => {
    if (!__DEV__ || typeof window === 'undefined') return;
    const w = window as unknown as { __worldTeleport?: (x: number, z: number) => void };
    w.__worldTeleport = (x, z) => (state.current.at = { x, z });
    return () => {
      delete w.__worldTeleport;
    };
  }, []);

  useFrame((_, raw) => {
    const dt = Math.min(raw, 0.1);
    const s = state.current;
    // The stick wins over a tapped point; a tap walks there and stops.
    const pushed = input.current.x !== 0 || input.current.z !== 0;
    if (pushed) target.current = null;
    const drive = pushed ? input.current : towards(s.at, target.current);
    if (!pushed && target.current && drive.x === 0 && drive.z === 0) target.current = null;
    const next = step(s.at, s.heading, drive, dt, SPEED, Infinity);
    const to = slide(map, solid, s.at, next.at);
    // Walking into something stops a tapped walk instead of pushing against it.
    if (to === s.at && target.current) target.current = null;
    s.at = to;
    s.heading = next.heading;
    s.t += dt;
    const a = actions.current;
    if (a) {
      const walking = next.moving && !still;
      if (walking !== a.walk.isRunning()) {
        if (walking) a.walk.reset().fadeIn(0.15).play();
        else a.walk.fadeOut(0.2);
      }
      a.walk.timeScale = Math.max(0.5, Math.hypot(drive.x, drive.z)) * 1.2;
    }
    if (figure && !still) figure.mixer.update(dt);
    if (avatar.current) {
      avatar.current.position.set(s.at.x, standAt(map, s.at) + (next.moving && !still ? Math.abs(Math.sin(s.t * 9)) * 0.05 : 0), s.at.z);
      avatar.current.rotation.y = s.heading;
    }
    // The creature trails a little behind and hops while it catches up.
    const spot = follow(s.petAt, s.at, 1.1);
    const moved = Math.hypot(spot.x - s.petAt.x, spot.z - s.petAt.z) > 0.01;
    s.petAt = { x: ease(s.petAt.x, spot.x, 6, dt), z: ease(s.petAt.z, spot.z, 6, dt) };
    // A rigged creature walks while it catches up and hops when it sets off; one without clips hops all the way.
    const animator = creatureAnimator(petModel);
    const petWalking = moved && !still;
    if (animator && petWalking !== s.petWalking) {
      animator.loop(petWalking ? 'walk' : 'idle');
      if (petWalking) animator.jump();
    }
    s.petWalking = petWalking;
    if (animator && !still) animator.update(dt);
    const hops = !animator?.has('walk');
    if (pet.current) {
      pet.current.position.set(s.petAt.x, standAt(map, s.petAt) + (petWalking && hops ? Math.abs(Math.sin(s.t * 12)) * 0.15 : 0), s.petAt.z);
      pet.current.rotation.y = Math.atan2(s.at.x - s.petAt.x, s.at.z - s.petAt.z);
    }
    // A fixed angle that follows, as in a village game: no turning, so the stick always means the same direction.
    const ground = standAt(map, s.at);
    const goal = new Vector3(s.at.x + CAMERA.x, ground + CAMERA.y, s.at.z + CAMERA.z);
    if (aerial) {
      if (camera.far < 500) {
        camera.far = 500;
        (camera as PerspectiveCamera).updateProjectionMatrix();
      }
      camera.position.set(0, 190, 150);
      camera.lookAt(0, 0, 8);
    } else if (still) camera.position.copy(goal);
    else camera.position.set(ease(camera.position.x, goal.x, 4, dt), ease(camera.position.y, goal.y, 4, dt), ease(camera.position.z, goal.z, 4, dt));
    if (!aerial) camera.lookAt(s.at.x, ground + 0.8, s.at.z);

    const near = nearPlace(map, s.at, !!chest, neighbours) ?? gatherable(map, s.at, spots, picked);
    if (!samePlace(near, s.near)) {
      s.near = near;
      onNear(near);
    }
    const region = regionAt(map, s.at);
    if (region !== s.region) {
      s.region = region;
      onRegion?.(region);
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
        {petModel ? (
          <primitive object={petModel} />
        ) : (
          <>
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
          </>
        )}
      </group>
    </>
  );
}

const NONE: ReadonlySet<string> = new Set();
const FISHING: Vec = { x: 0, z: 0 };

/** The props whose spot was used today. */
const pickedProps = (spots: Spot[], picked: ReadonlySet<string>): ReadonlySet<number> =>
  new Set(spots.filter((s) => s.prop !== undefined && picked.has(s.key)).map((s) => s.prop!));

/** Something to gather in reach, else water to fish in. */
function gatherable(map: WorldMap, at: Vec, spots: Spot[], picked: ReadonlySet<string>): Place | null {
  const spot = nearSpot(spots, at, picked);
  if (spot) return { key: 'gather', at: spot.at, spot };
  const water = waterNear(map, at);
  const key = water ? fishingSpot(water, picked) : null;
  // Fishing is one place per water and spot (no position), so the button stays while walking along the shore.
  return water && key ? { key: 'fish', at: FISHING, water, spot: key } : null;
}

/** Today's dig spots: the dig spot model, or a cross in the ground while it loads. */
function DigMarks({ map, spots, picked }: { map: WorldMap; spots: Spot[]; picked: ReadonlySet<string> }) {
  const model = useWorldModel('dig_spot', { width: 1.1, depth: 1.1, height: 0.35 });
  if (model)
    return (
      <>
        {spots
          .filter((s) => s.kind === 'fossil' && !picked.has(s.key))
          .map((s) => (
            <primitive key={s.key} object={model.clone(true)} position={[s.at.x, standAt(map, s.at), s.at.z]} />
          ))}
      </>
    );
  return (
    <>
      {spots
        .filter((s) => s.kind === 'fossil' && !picked.has(s.key))
        .map((s) => (
          <group key={s.key} position={[s.at.x, standAt(map, s.at) + 0.03, s.at.z]}>
            {[Math.PI / 4, -Math.PI / 4].map((turn) => (
              <mesh key={turn} rotation={[0, turn, 0]}>
                <boxGeometry args={[0.9, 0.04, 0.16]} />
                <meshToonMaterial color="#6b4a2f" />
              </mesh>
            ))}
          </group>
        ))}
    </>
  );
}

/** Battery saver: draws 30 times a second instead of every frame. */
function Throttle() {
  const invalidate = useThree((s) => s.invalidate);
  useEffect(() => {
    const timer = setInterval(() => invalidate(), 1000 / 30);
    return () => clearInterval(timer);
  }, [invalidate]);
  return null;
}

export function WorldScene(props: SceneProps) {
  const { map, hour, saver, chest, still, aerial, spots = [], picked = NONE } = props;
  const target = useRef<Vec | null>(null);
  const sky = skyAt(hour);
  const { props: growth } = island(map);
  const hidden = useMemo(() => pickedProps(spots, picked), [spots, picked]);
  return (
    <Canvas flat dpr={saver ? 1 : [1, 2]} frameloop={saver ? 'demand' : 'always'} camera={{ position: [0, 13, 13], fov: 42, far: aerial ? 500 : 160 }}>
      {saver ? <Throttle /> : null}
      <color attach="background" args={[sky.sky]} />
      {aerial ? null : <fog attach="fog" args={[sky.sky, 45, 110]} />}
      <ambientLight intensity={sky.ambient} />
      <directionalLight position={[4, 8, 5]} intensity={sky.sun} />
      {sky.night ? <pointLight position={[0, 4, 0]} intensity={12} distance={22} color="#ffd27a" /> : null}
      <Terrain map={map} onTap={(at) => (target.current = at)} />
      <Props props={growth} picked={hidden} />
      <DigMarks map={map} spots={spots} picked={picked} />
      <Landmarks map={map} />
      {chest ? <Chest kind={chest} at={map.chest} y={standAt(map, map.chest)} still={still} /> : null}
      <Walker {...props} target={target} />
    </Canvas>
  );
}
