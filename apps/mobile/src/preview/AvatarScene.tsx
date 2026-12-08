// The 3D stage: one figure on one skeleton, with an orbiting camera. Web only.

import { Canvas, useFrame, useThree } from '@react-three/fiber';
import { useEffect, useState } from 'react';
import {
  AnimationMixer,
  SRGBColorSpace,
  TextureLoader,
  type Mesh,
  type MeshStandardMaterial,
  type Object3D,
  type SkinnedMesh,
  type Texture,
} from 'three';
import { OrbitControls } from 'three/addons/controls/OrbitControls.js';
import { GLTFLoader } from 'three/addons/loaders/GLTFLoader.js';

import { manifest, urlOf } from './models';
import { bindToRig } from './rig';

/** One item id per slot (`shoes` is empty for bare feet), and two colours. */
export type Look = { hair: string; face: string; top: string; bottom: string; shoes: string; hairColor: string; skin: string };

export type Figure = {
  root: Object3D;
  /** One per model file: the colours of an item share it. */
  models: { file: string; meshes: SkinnedMesh[]; maps: (Texture | null)[] }[];
  textures: Map<string, Texture>;
  mixer: AnimationMixer;
};

async function loadFigure(): Promise<Figure> {
  const loader = new GLTFLoader();
  const load = (file: string) => loader.loadAsync(urlOf(file));
  const files = [...new Set(manifest.items.map((item) => item.file))];
  const names = manifest.items.flatMap((item) => item.texture ?? []);
  const [body, wave, parts, images] = await Promise.all([
    load(manifest.base.file),
    load(manifest.animations[0].file),
    Promise.all(files.map(load)),
    Promise.all(names.map((name) => new TextureLoader().loadAsync(urlOf(name)))),
  ]);
  const root = body.scene;
  const models = files.map((file, i) => {
    const meshes = bindToRig(parts[i].scene, root);
    return { file, meshes, maps: meshes.map((mesh) => (mesh.material as MeshStandardMaterial).map) };
  });
  for (const texture of images) {
    // As glTF stores its own textures.
    texture.flipY = false;
    texture.colorSpace = SRGBColorSpace;
  }
  const textures = new Map(names.map((name, i) => [name, images[i]]));
  // Culling uses the rest pose's bounds, which a waving arm leaves.
  root.traverse((o) => {
    o.frustumCulled = false;
  });
  const mixer = new AnimationMixer(root);
  // The clip starts and ends in the rest pose, so it loops without a jump.
  mixer.clipAction(wave.animations[0]).play();
  return { root, models, textures, mixer };
}

function paint(root: Object3D, name: string, color: string) {
  root.traverse((o) => {
    const material = (o as Mesh).material as MeshStandardMaterial | undefined;
    if (material?.name === name) material.color.set(color);
  });
}

type Props = { look: Look; onReady: (figure: Figure) => void; onError: () => void };

function Model({ look, onReady, onError }: Props) {
  const [figure, setFigure] = useState<Figure | null>(null);

  useEffect(() => {
    let gone = false;
    loadFigure().then(
      (loaded) => {
        if (gone) return;
        setFigure(loaded);
        onReady(loaded);
      },
      (error) => {
        console.error(error);
        if (!gone) onError();
      },
    );
    return () => {
      gone = true;
    };
  }, [onReady, onError]);

  useEffect(() => {
    if (!figure) return;
    // One item per slot.
    const worn = manifest.items.filter((item) => look[item.slot as keyof Look] === item.id);
    for (const model of figure.models) {
      const item = worn.find((one) => one.file === model.file);
      model.meshes.forEach((mesh, i) => {
        mesh.visible = !!item;
        if (!item) return;
        const material = mesh.material as MeshStandardMaterial;
        material.map = item.texture ? (figure.textures.get(item.texture) ?? null) : model.maps[i];
        // An item without a texture takes its colour directly.
        if (material.name === manifest.colors.cloth.material) material.color.set(item.swatch ?? manifest.colors.cloth.default);
      });
    }
    // A worn item can hide the skin it covers, such as the feet inside a shoe.
    const hidden = new Set(worn.flatMap((item) => item.hides as string[]));
    for (const [zone, name] of Object.entries(manifest.base.zones)) {
      const skin = figure.root.getObjectByName(name);
      if (skin) skin.visible = !hidden.has(zone);
    }
    paint(figure.root, manifest.colors.skin.material, look.skin);
    paint(figure.root, manifest.colors.hair.material, look.hairColor);
  }, [figure, look]);

  useFrame((_, delta) => figure?.mixer.update(delta));

  return figure ? <primitive object={figure.root} /> : null;
}

/** Drag to turn the camera around the figure, scroll or pinch to zoom. */
function Orbit() {
  const camera = useThree((s) => s.camera);
  const element = useThree((s) => s.gl.domElement);
  useEffect(() => {
    const controls = new OrbitControls(camera, element);
    controls.target.set(0, 0.85, 0);
    controls.enablePan = false;
    controls.minDistance = 1.2;
    controls.maxDistance = 7;
    controls.update();
    return () => controls.dispose();
  }, [camera, element]);
  return null;
}

export function AvatarScene(props: Props) {
  return (
    // `flat` turns tone mapping off, so the colours match the swatches.
    <Canvas flat camera={{ position: [0, 1.1, 3.6], fov: 35 }}>
      <ambientLight intensity={1.8} />
      <directionalLight position={[2, 3, 4]} intensity={1.4} />
      <directionalLight position={[-3, 2, -3]} intensity={0.6} />
      <Model {...props} />
      <Orbit />
    </Canvas>
  );
}
