// The 3D stage: one figure on one skeleton, with an orbiting camera. Web only.

import { Canvas, useFrame, useThree } from '@react-three/fiber';
import { useEffect, useState } from 'react';
import { AnimationMixer, type AnimationAction, type Mesh, type MeshStandardMaterial, type Object3D, type SkinnedMesh } from 'three';
import { OrbitControls } from 'three/addons/controls/OrbitControls.js';
import { GLTFLoader } from 'three/addons/loaders/GLTFLoader.js';

import { manifest, urlOf } from './models';
import { bindToRig } from './rig';

export type Look = { hair: string; face: string; hairColor: string; skin: string };

type Figure = {
  root: Object3D;
  items: { id: string; slot: string; meshes: SkinnedMesh[] }[];
  mixer: AnimationMixer;
  wave: AnimationAction;
};

async function loadFigure(): Promise<Figure> {
  const loader = new GLTFLoader();
  const load = (file: string) => loader.loadAsync(urlOf(file));
  const [body, wave, ...parts] = await Promise.all([
    load(manifest.base.file),
    load(manifest.animations[0].file),
    ...manifest.items.map((item) => load(item.file)),
  ]);
  const root = body.scene;
  const items = manifest.items.map((item, i) => ({ id: item.id, slot: item.slot, meshes: bindToRig(parts[i].scene, root) }));
  // Culling uses the rest pose's bounds, which a waving arm leaves.
  root.traverse((o) => {
    o.frustumCulled = false;
  });
  const mixer = new AnimationMixer(root);
  const action = mixer.clipAction(wave.animations[0]);
  return { root, items, mixer, wave: action };
}

function paint(root: Object3D, name: string, color: string) {
  root.traverse((o) => {
    const material = (o as Mesh).material as MeshStandardMaterial | undefined;
    if (material?.name === name) material.color.set(color);
  });
}

function Model({ look, waving, onReady, onError }: { look: Look; waving: boolean; onReady: () => void; onError: () => void }) {
  const [figure, setFigure] = useState<Figure | null>(null);

  useEffect(() => {
    let gone = false;
    loadFigure().then(
      (loaded) => {
        if (gone) return;
        setFigure(loaded);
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
  }, [onReady, onError]);

  useEffect(() => {
    if (!figure) return;
    for (const item of figure.items) {
      // One hair and one face at a time; the only top and bottom stay on.
      const shown = item.slot === 'hair' ? item.id === look.hair : item.slot === 'face' ? item.id === look.face : true;
      for (const mesh of item.meshes) mesh.visible = shown;
    }
    paint(figure.root, manifest.colors.skin.material, look.skin);
    paint(figure.root, manifest.colors.hair.material, look.hairColor);
    paint(figure.root, manifest.colors.cloth.material, manifest.colors.cloth.default);
  }, [figure, look]);

  useEffect(() => {
    if (!figure) return;
    // The clip starts and ends in the rest pose, so it loops without a jump.
    if (waving) figure.wave.reset().play();
    else figure.wave.stop();
  }, [figure, waving]);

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

export function AvatarScene(props: { look: Look; waving: boolean; onReady: () => void; onError: () => void }) {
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
