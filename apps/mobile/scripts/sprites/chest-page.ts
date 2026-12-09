// Runs inside the browser of render-chest-sprites.mjs: poses a chest model at a
// point of its "Open" clip and draws it with a clear background.

import { AmbientLight, AnimationMixer, Color, DirectionalLight, PerspectiveCamera, Scene, WebGLRenderer, type Mesh, type MeshStandardMaterial } from 'three';
import { GLTFLoader } from 'three/addons/loaders/GLTFLoader.js';

const SIZE = 256;
type Spec = { file: string; /** 0 shut, 1 open. */ lid: number; /** Colour for the material named `Teal`, for the silver and golden chest. */ rail?: string };
type ChestWindow = { chest: (spec: Spec) => Promise<string> };

const renderer = new WebGLRenderer({ antialias: true, alpha: true, preserveDrawingBuffer: true });
renderer.setSize(SIZE, SIZE, false);
const camera = new PerspectiveCamera(35, 1, 0.1, 50);
camera.position.set(0, 1.45, 3.7);
camera.lookAt(0, 0.7, 0);

(window as unknown as ChestWindow).chest = async ({ file, lid, rail }) => {
  const gltf = await new GLTFLoader().loadAsync(`/assets/chest/export/${file}.glb`);
  const scene = new Scene();
  const sun = new DirectionalLight(0xffffff, 1.4);
  sun.position.set(2, 3, 4);
  const back = new DirectionalLight(0xffffff, 0.6);
  back.position.set(-3, 2, -3);
  scene.add(new AmbientLight(0xffffff, 1.8), sun, back, gltf.scene);
  if (rail) {
    gltf.scene.traverse((o) => {
      const material = (o as Mesh).material as MeshStandardMaterial | undefined;
      if (material?.name === 'Teal') material.color.set(new Color(rail));
    });
  }
  const open = gltf.animations.find((a) => a.name === 'Open')!;
  const mixer = new AnimationMixer(gltf.scene);
  mixer.clipAction(open).play();
  // The clip shakes the chest first and ends where it started to loop: shut at 0, then the last
  // stretch is the lid swinging up, so the frames after the first are spread over that stretch.
  const end = open.duration - 0.02;
  mixer.setTime(lid === 0 ? 0 : 1.3 + lid * (end - 1.3));
  renderer.render(scene, camera);
  return renderer.domElement.toDataURL();
};
