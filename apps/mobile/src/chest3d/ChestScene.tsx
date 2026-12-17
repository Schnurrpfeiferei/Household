// The opening of a chest, drawn live with three.js (#232). The chest is its own
// model with its own clips: Idle while the server answers, Open stretched so the
// lid pops at the burst of the rarity, then OpenIdle. Behind it a night sky with
// stars, a stone podium, rays of light and floating motes; at the burst confetti
// flies and a piece of clothing rises out of the chest as its own 3D model.
// Web only, loaded lazily by ChestStage (stage.tsx); phones draw stage.native.tsx.

import { Canvas, useFrame, useThree } from '@react-three/fiber';
import { useEffect, useMemo, useRef, useState, type MutableRefObject } from 'react';
import {
  AdditiveBlending,
  AnimationMixer,
  BackSide,
  Box3,
  BufferAttribute,
  BufferGeometry,
  Color,
  DoubleSide,
  Group,
  InstancedMesh,
  LoopRepeat,
  Matrix4,
  Mesh,
  MeshStandardMaterial,
  Object3D,
  PlaneGeometry,
  Points,
  PointsMaterial,
  Quaternion,
  ShaderMaterial,
  SRGBColorSpace,
  TextureLoader,
  Vector3,
  type AnimationAction,
  type PointLight,
  type SkinnedMesh,
} from 'three';
import { GLTFLoader } from 'three/addons/loaders/GLTFLoader.js';

import { confettiPalette, openClipTime, openingFrame, particleAt, particles, type Frame } from '../features/chestOpening';
import type { Rarity } from '../features/quests';
import { manifest, urlOf } from '../avatar3d/models';
import { creatureAnimator, loadCreature } from '../creatures3d/load';
import { chestKind, RAIL_MATERIAL, type ChestFile } from './kinds';
import type { ChestClock, ChestStageProps } from './stage.types';
import { placed, worldModel } from '../world/models';

const FILES: Record<ChestFile, number | string | { uri: string }> = {
  chest_creature: require('../../assets/chest/export/chest_creature.glb'),
  chest_cloth: require('../../assets/chest/export/chest_cloth.glb'),
  chest_utility: require('../../assets/chest/export/chest_utility.glb'),
};
const uri = (m: number | string | { uri: string }) => (typeof m === 'string' ? m : typeof m === 'number' ? String(m) : m.uri);

export type ChestSceneProps = ChestStageProps & { onReady: () => void; onError: () => void };

const frameOf = (clock: ChestClock): Frame => openingFrame(clock.t ?? 0, clock.rarity);
const WARM = new Color('#fff1c9');
const CHEST_HEIGHT = 0.9;
const CHEST_WIDTH = 1.0;

// ---------------------------------------------------------------- the background

const SKY_VERTEX = `
varying vec3 vDir;
void main() {
  vDir = normalize(position);
  gl_Position = projectionMatrix * modelViewMatrix * vec4(position, 1.0);
}`;
const SKY_FRAGMENT = `
uniform vec3 top; uniform vec3 horizon; uniform vec3 bottom; uniform vec3 tint; uniform float amount;
varying vec3 vDir;
void main() {
  float h = vDir.y;
  vec3 sky = h > 0.0 ? mix(horizon, top, pow(h, 0.6)) : mix(horizon, bottom, pow(-h, 0.4));
  float band = exp(-abs(h - 0.05) * 7.0);
  gl_FragColor = vec4(sky + tint * band * amount, 1.0);
}`;

/** A night sky: deep blue above, a violet glow on the horizon that takes the rarity's colour. */
function Sky({ clock }: { clock: MutableRefObject<ChestClock> }) {
  const material = useMemo(
    () =>
      new ShaderMaterial({
        vertexShader: SKY_VERTEX,
        fragmentShader: SKY_FRAGMENT,
        side: BackSide,
        depthWrite: false,
        uniforms: {
          top: { value: new Color('#0b0a24') },
          horizon: { value: new Color('#3d2a63') },
          bottom: { value: new Color('#120f22') },
          tint: { value: new Color('#ffffff') },
          amount: { value: 0 },
        },
      }),
    [],
  );
  useFrame(() => {
    const c = clock.current;
    const f = frameOf(c);
    material.uniforms.tint.value.set(f.tell > 0.05 ? c.color : '#fff1c9');
    material.uniforms.amount.value = 0.12 + 0.35 * f.glow * (c.t === null ? 0.3 : 1);
  });
  return (
    <mesh material={material} renderOrder={-1}>
      <sphereGeometry args={[40, 32, 16]} />
    </mesh>
  );
}

function stream(seed: number) {
  let a = seed >>> 0;
  return () => {
    a = (a + 0x6d2b79f5) >>> 0;
    let t = a;
    t = Math.imul(t ^ (t >>> 15), t | 1);
    t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}

/** Stars over the upper half of the sky, turning very slowly. */
function Stars({ clock }: { clock: MutableRefObject<ChestClock> }) {
  const points = useMemo(() => {
    const next = stream(17);
    const count = 420;
    const at = new Float32Array(count * 3);
    for (let i = 0; i < count; i++) {
      const yaw = next() * Math.PI * 2;
      const pitch = 0.08 + next() * 1.3;
      const r = 34;
      at.set([Math.cos(yaw) * Math.cos(pitch) * r, Math.sin(pitch) * r, Math.sin(yaw) * Math.cos(pitch) * r], i * 3);
    }
    const geometry = new BufferGeometry();
    geometry.setAttribute('position', new BufferAttribute(at, 3));
    return new Points(geometry, new PointsMaterial({ color: '#f4efff', size: 0.16, sizeAttenuation: true, transparent: true, opacity: 0.85, depthWrite: false }));
  }, []);
  useFrame((_, dt) => {
    if (!clock.current.still) points.rotation.y += dt * 0.01;
  });
  return <primitive object={points} />;
}

/** The ground and a round stone podium with a glowing rim in the rarity's colour. */
function Podium({ clock }: { clock: MutableRefObject<ChestClock> }) {
  const rim = useRef<MeshStandardMaterial>(null);
  useFrame(() => {
    const c = clock.current;
    const f = frameOf(c);
    if (!rim.current) return;
    rim.current.emissive.set(f.tell > 0.05 ? c.color : '#ffd98a');
    rim.current.emissiveIntensity = 0.35 + 1.4 * f.glow * (c.t === null ? 0.4 : 1);
  });
  return (
    <group>
      <mesh rotation={[-Math.PI / 2, 0, 0]} position={[0, -0.2, 0]}>
        <circleGeometry args={[30, 48]} />
        <meshStandardMaterial color="#1a1530" roughness={1} />
      </mesh>
      <mesh position={[0, -0.1, 0]}>
        <cylinderGeometry args={[1.15, 1.32, 0.2, 48]} />
        <meshStandardMaterial color="#4a4366" roughness={0.9} />
      </mesh>
      <mesh position={[0, 0.005, 0]} rotation={[-Math.PI / 2, 0, 0]}>
        <circleGeometry args={[1.08, 48]} />
        <meshStandardMaterial color="#5b5380" roughness={0.85} />
      </mesh>
      <mesh position={[0, 0.006, 0]} rotation={[-Math.PI / 2, 0, 0]}>
        <ringGeometry args={[1.08, 1.15, 64]} />
        <meshStandardMaterial ref={rim} color="#2a2440" emissive="#ffd98a" emissiveIntensity={0.4} />
      </mesh>
    </group>
  );
}

const RAY_VERTEX = `
varying vec2 vUv;
void main() { vUv = uv; gl_Position = projectionMatrix * modelViewMatrix * vec4(position, 1.0); }`;
const RAY_FRAGMENT = `
uniform vec3 color; uniform float opacity;
varying vec2 vUv;
void main() {
  float across = 1.0 - abs(vUv.x - 0.5) * 2.0;
  float along = (1.0 - vUv.y) * smoothstep(0.0, 0.15, vUv.y);
  gl_FragColor = vec4(color, pow(across, 2.0) * along * opacity);
}`;

/** Rays of light fanning out behind the chest; they grow with the charge and turn the rarity's colour. */
function Rays({ clock }: { clock: MutableRefObject<ChestClock> }) {
  const group = useRef<Group>(null);
  const material = useMemo(
    () =>
      new ShaderMaterial({
        vertexShader: RAY_VERTEX,
        fragmentShader: RAY_FRAGMENT,
        transparent: true,
        depthWrite: false,
        blending: AdditiveBlending,
        side: DoubleSide,
        uniforms: { color: { value: new Color('#fff1c9') }, opacity: { value: 0 } },
      }),
    [],
  );
  const geometry = useMemo(() => new PlaneGeometry(0.55, 4.2).translate(0, 2.1, 0), []);
  const rays = 12;
  useFrame((_, dt) => {
    const c = clock.current;
    const f = frameOf(c);
    material.uniforms.color.value.set(f.tell > 0.05 ? c.color : '#fff1c9');
    material.uniforms.opacity.value = c.t === null ? 0.16 : 0.12 + 0.5 * f.glow;
    if (group.current && !c.still) group.current.rotation.z += dt * (c.t === null ? 0.05 : 0.05 + 0.25 * f.glow);
  });
  return (
    <group ref={group} position={[0, 0.6, -1.1]}>
      {Array.from({ length: rays }, (_, i) => (
        <mesh key={i} geometry={geometry} material={material} rotation={[0, 0, (i / rays) * Math.PI * 2]} scale={[1, i % 2 ? 0.75 : 1, 1]} />
      ))}
    </group>
  );
}

/** Little lights that drift up around the podium. */
function Motes({ clock }: { clock: MutableRefObject<ChestClock> }) {
  const count = 70;
  const { points, seeds } = useMemo(() => {
    const next = stream(5);
    const seeds = Array.from({ length: count }, () => ({ angle: next() * Math.PI * 2, r: 0.6 + next() * 2.4, speed: 0.08 + next() * 0.18, phase: next() * 3 }));
    const geometry = new BufferGeometry();
    geometry.setAttribute('position', new BufferAttribute(new Float32Array(count * 3), 3));
    const material = new PointsMaterial({ color: '#ffe7a8', size: 0.05, transparent: true, opacity: 0.8, blending: AdditiveBlending, depthWrite: false });
    return { points: new Points(geometry, material), seeds };
  }, []);
  useFrame(({ clock: time }) => {
    const c = clock.current;
    const s = c.still ? 0 : time.elapsedTime;
    const at = points.geometry.getAttribute('position') as BufferAttribute;
    seeds.forEach((m, i) => {
      const y = (m.phase + s * m.speed) % 3;
      at.setXYZ(i, Math.cos(m.angle + s * 0.05) * m.r, y, Math.sin(m.angle + s * 0.05) * m.r - 0.3);
    });
    at.needsUpdate = true;
    (points.material as PointsMaterial).color.set(frameOf(c).tell > 0.5 ? c.color : '#ffe7a8');
  });
  return <primitive object={points} />;
}

// ---------------------------------------------------------------- the chest

type Loaded = { root: Object3D; mixer: AnimationMixer; idle?: AnimationAction; open?: AnimationAction; rest?: AnimationAction };

/** The chest itself: Idle while waiting, Open on the timeline of the rarity, then OpenIdle. */
function Chest({ kind, clock, onReady, onError }: { kind: string; clock: MutableRefObject<ChestClock>; onReady: () => void; onError: () => void }) {
  const [chest, setChest] = useState<Loaded | null>(null);
  const shaker = useRef<Group>(null);
  const resting = useRef(false);
  useEffect(() => {
    let gone = false;
    const spec = chestKind(kind);
    new GLTFLoader().loadAsync(uri(FILES[spec.file])).then(
      (gltf) => {
        if (gone) return;
        const root = gltf.scene;
        if (spec.rail) {
          root.traverse((o) => {
            const material = (o as Mesh).material as MeshStandardMaterial | undefined;
            if (material?.name === RAIL_MATERIAL) material.color.set(new Color(spec.rail));
          });
        }
        root.traverse((o) => {
          o.frustumCulled = false;
        });
        // Every chest about a metre tall and narrow enough for a phone held upright, whatever its model's units.
        const size = new Box3().setFromObject(root).getSize(new Vector3());
        root.scale.setScalar(Math.min(CHEST_HEIGHT / Math.max(size.y, 0.001), CHEST_WIDTH / Math.max(size.x, size.z, 0.001)));
        const mixer = new AnimationMixer(root);
        const clip = (name: string) => gltf.animations.find((a) => a.name === name);
        const idleClip = clip('Idle');
        const openClip = clip('Open');
        const restClip = clip('OpenIdle');
        const idle = idleClip ? mixer.clipAction(idleClip) : undefined;
        const open = openClip ? mixer.clipAction(openClip) : undefined;
        const rest = restClip ? mixer.clipAction(restClip) : undefined;
        rest?.setLoop(LoopRepeat, Infinity);
        idle?.play();
        setChest({ root, mixer, idle, open, rest });
        onReady();
      },
      (error) => {
        console.error(error);
        if (!gone) onError();
      },
    );
    return () => {
      gone = true;
    };
  }, [kind, onReady, onError]);

  useFrame((_, dt) => {
    if (!chest) return;
    const c = clock.current;
    const delta = Math.min(dt, 0.1);
    if (c.t === null) {
      if (!c.still) chest.mixer.update(delta);
    } else if (chest.open) {
      const at = openClipTime(c.t, c.rarity, chest.open.getClip().duration);
      if (at.done && chest.rest) {
        if (!resting.current) {
          resting.current = true;
          chest.open.stop();
          chest.rest.reset().play();
        }
        if (!c.still) chest.mixer.update(delta);
      } else {
        if (chest.idle?.isRunning()) chest.idle.stop();
        if (!chest.open.isRunning()) chest.open.play();
        chest.open.paused = true;
        chest.open.time = at.time;
        chest.mixer.update(0);
      }
    }
    // The rarity's own shake on top of the clip, harder the rarer.
    const f = frameOf(c);
    if (shaker.current) {
      shaker.current.position.set(f.shake.x * 0.012, -f.shake.y * 0.008, 0);
      shaker.current.rotation.z = (-f.shake.rotation * Math.PI) / 180 * 0.6;
    }
  });

  return chest ? (
    <group ref={shaker}>
      <primitive object={chest.root} rotation={[0, -0.35, 0]} />
    </group>
  ) : null;
}

/** A light inside the chest that floods out at the burst. */
function Burst({ clock }: { clock: MutableRefObject<ChestClock> }) {
  const light = useRef<PointLight>(null);
  useFrame(() => {
    const c = clock.current;
    const f = frameOf(c);
    if (!light.current) return;
    light.current.color.set(f.tell > 0.05 ? c.color : WARM);
    light.current.intensity = c.t === null ? 0 : f.phase === 'charge' ? f.glow * 2 : 3 + f.flash * 12;
  });
  return <pointLight ref={light} position={[0, 0.7, 0.25]} distance={5} decay={1.4} intensity={0} />;
}

/** Confetti thrown at the burst: the same pieces and paths as the flat opening, in depth. */
function Confetti({ clock, seed, rarity, color: base }: { clock: MutableRefObject<ChestClock>; seed: number; rarity: Rarity; color: string }) {
  const pieces = useMemo(() => particles(seed, rarity), [seed, rarity]);
  const depth = useMemo(() => {
    const next = stream(seed + 1);
    return pieces.map(() => (next() - 0.5) * 1.4);
  }, [pieces, seed]);
  const mesh = useMemo(() => {
    const m = new InstancedMesh(new PlaneGeometry(1, 0.55), new MeshStandardMaterial({ side: DoubleSide, roughness: 0.6, metalness: 0.2, emissive: '#222' }), pieces.length);
    m.frustumCulled = false;
    return m;
  }, [pieces]);
  const palette = useMemo(() => confettiPalette(rarity, base), [rarity, base]);
  useEffect(() => {
    const color = new Color();
    pieces.forEach((p, i) => mesh.setColorAt(i, color.set(palette[p.color % palette.length])));
    if (mesh.instanceColor) mesh.instanceColor.needsUpdate = true;
  }, [mesh, pieces, palette]);
  const matrix = useMemo(() => new Matrix4(), []);
  const q = useMemo(() => new Quaternion(), []);
  const axis = useMemo(() => new Vector3(0.4, 1, 0.3).normalize(), []);
  useFrame(() => {
    const f = frameOf(clock.current);
    const unit = 0.028;
    pieces.forEach((p, i) => {
      const at = particleAt(p, f.burstSeconds);
      const shown = clock.current.t !== null && f.phase !== 'charge' && at.opacity > 0.05;
      const size = shown ? p.size * unit * 2 * Math.min(1, at.opacity) : 0;
      q.setFromAxisAngle(axis, (at.rotation * Math.PI) / 180);
      matrix.compose(new Vector3(at.x * unit, 0.75 - (at.y - 4) * unit, 0.2 + depth[i] * Math.min(1, f.burstSeconds * 2)), q, new Vector3(size, size, size));
      mesh.setMatrixAt(i, matrix);
    });
    mesh.instanceMatrix.needsUpdate = true;
  });
  return <primitive object={mesh} />;
}

// ---------------------------------------------------------------- the reward

type Item = (typeof manifest.items)[number] & { texture?: string; swatch?: string };

/** One piece of clothing on its own: the meshes of its model at rest, in its own colours. */
async function loadItem(id: string): Promise<Group | null> {
  const item = manifest.items.find((one) => one.id === id) as Item | undefined;
  if (!item) return null;
  const gltf = await new GLTFLoader().loadAsync(urlOf(item.file));
  const map = item.texture ? await new TextureLoader().loadAsync(urlOf(item.texture)) : null;
  if (map) {
    // As glTF stores its own textures.
    map.flipY = false;
    map.colorSpace = SRGBColorSpace;
  }
  const group = new Group();
  gltf.scene.traverse((o) => {
    if (!(o as SkinnedMesh).isSkinnedMesh) return;
    const mesh = o as SkinnedMesh;
    const material = (mesh.material as MeshStandardMaterial).clone();
    if (map) material.map = map;
    if (material.name === manifest.colors.cloth.material) material.color.set(item.swatch ?? manifest.colors.cloth.default);
    group.add(new Mesh(mesh.geometry, material));
  });
  // Centred on itself and about half a metre big, whatever the slot.
  const box = new Box3().setFromObject(group);
  const middle = box.getCenter(new Vector3());
  const extent = box.getSize(new Vector3());
  group.children.forEach((child) => child.position.sub(middle));
  const holder = new Group();
  holder.add(group);
  group.scale.setScalar(0.5 / Math.max(extent.x, extent.y, extent.z, 0.001));
  return holder;
}

/** A creature on its own, standing on a point just under its middle so it turns around itself. */
async function loadCreatureReward(species: string): Promise<Group | null> {
  const model = await loadCreature(species, 0.85);
  if (!model) return null;
  const holder = new Group();
  model.position.y = -0.4;
  holder.add(model);
  holder.userData.animator = creatureAnimator(model);
  return holder;
}

/** A boost item's model (a snack, a potion, a tonic), centred on itself and about half a metre tall. */
async function loadBoost(key: string): Promise<Group | null> {
  const model = await worldModel(key);
  if (!model) return null;
  const item = placed(model, { height: 0.5 });
  item.position.y = -0.25;
  const holder = new Group();
  holder.add(item);
  return holder;
}

/** The clothing, the creature or the boost item rises out of the chest, turns and floats. */
function Reward({ item, creature, boost, clock }: { item: string | null; creature: string | null; boost: string | null; clock: MutableRefObject<ChestClock> }) {
  const [model, setModel] = useState<Group | null>(null);
  useEffect(() => {
    let gone = false;
    const load = creature ? loadCreatureReward(creature) : item ? loadItem(item) : boost ? loadBoost(boost) : Promise.resolve(null);
    load.then(
      (loaded) => !gone && setModel(loaded),
      (error) => console.error(error),
    );
    return () => {
      gone = true;
    };
  }, [item, creature, boost]);
  useEffect(() => () => creatureAnimator(model)?.dispose(), [model]);
  // A rigged creature breathes while it turns, and jumps for joy once it is out.
  const jumped = useRef(false);
  useFrame(({ clock: time }, dt) => {
    if (!model) return;
    const c = clock.current;
    const f = frameOf(c);
    const s = f.creature.scale;
    model.visible = c.t !== null && f.phase === 'reveal' && s > 0.01;
    const animator = creatureAnimator(model);
    if (animator && model.visible && s >= 0.98 && !jumped.current) {
      jumped.current = true;
      animator.jump();
    }
    if (animator && !c.still) animator.update(dt);
    model.scale.setScalar(Math.max(0.001, s));
    const bob = c.still ? 0 : Math.sin(time.elapsedTime * 1.6) * 0.04;
    model.position.set(0, 0.55 + 0.85 * Math.min(1, s) + bob, 0.45);
    if (!c.still) model.rotation.y += dt * 0.9;
  });
  return model ? <primitive object={model} /> : null;
}

// ---------------------------------------------------------------- the stage

/** The camera sways a little around the chest, so the scene feels alive. */
function Camera({ clock }: { clock: MutableRefObject<ChestClock> }) {
  const camera = useThree((s) => s.camera);
  // Aimed below the chest, so the chest sits in the upper half, clear of the texts at the bottom.
  const target = useMemo(() => new Vector3(0, 0.05, 0), []);
  useFrame(({ clock: time }) => {
    const s = clock.current.still ? 0 : time.elapsedTime;
    camera.position.set(Math.sin(s * 0.25) * 0.4, 1.5 + Math.sin(s * 0.17) * 0.05, 5.6);
    camera.lookAt(target);
  });
  return null;
}

export function ChestScene({ kind, clock, item, creature = null, boost = null, burst, onReady, onError }: ChestSceneProps) {
  return (
    // `flat` turns tone mapping off, so the chest has the colours of its pictures.
    <Canvas flat camera={{ position: [0, 1.5, 5.6], fov: 38 }} style={{ position: 'absolute', inset: 0 }}>
      <fog attach="fog" args={['#171230', 8, 30]} />
      <ambientLight intensity={1.2} />
      <hemisphereLight args={['#bfb6ff', '#2a2140', 0.8]} />
      <directionalLight position={[2, 3, 4]} intensity={1.5} />
      <directionalLight position={[-3, 2, -3]} intensity={0.7} color="#a9a0ff" />
      <Sky clock={clock} />
      <Stars clock={clock} />
      <Rays clock={clock} />
      <Podium clock={clock} />
      <Motes clock={clock} />
      <Chest kind={kind} clock={clock} onReady={onReady} onError={onError} />
      <Burst clock={clock} />
      {burst ? <Confetti clock={clock} {...burst} /> : null}
      {item || creature || boost ? <Reward item={item} creature={creature} boost={boost} clock={clock} /> : null}
      <Camera clock={clock} />
    </Canvas>
  );
}
