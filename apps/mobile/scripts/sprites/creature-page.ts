// Runs inside the browser of render-creature-sprites.mjs: draws one creature model, turned a little
// towards the viewer, centred and filling the picture, on a clear background.

import { AmbientLight, AnimationMixer, Box3, DirectionalLight, Group, PerspectiveCamera, Scene, SRGBColorSpace, Vector3, WebGLRenderer } from 'three';
import { GLTFLoader } from 'three/addons/loaders/GLTFLoader.js';

import { CREATURE_FACING, creatureClips } from '../../src/creatures3d/clips';

const SIZE = 256;
type CreatureWindow = { creature: (species: string) => Promise<string> };

const renderer = new WebGLRenderer({ antialias: true, alpha: true, preserveDrawingBuffer: true });
renderer.setSize(SIZE, SIZE, false);
renderer.outputColorSpace = SRGBColorSpace;

(window as unknown as CreatureWindow).creature = async (species) => {
  const gltf = await new GLTFLoader().loadAsync(`/assets/creatures/export/${species}.glb`);
  const scene = new Scene();
  const sun = new DirectionalLight(0xffffff, 2.2);
  sun.position.set(2, 3, 4);
  const back = new DirectionalLight(0xffffff, 0.6);
  back.position.set(-3, 2, -3);
  // A rigged model stands as at the start of its idle (or walk) clip, not in its rest pose.
  const clips = creatureClips(gltf.animations);
  const pose = clips.idle ?? clips.walk;
  if (pose) {
    const mixer = new AnimationMixer(gltf.scene);
    mixer.clipAction(pose).play();
    mixer.update(0);
  }
  gltf.scene.traverse((o) => (o.frustumCulled = false));
  // Turned to face the viewer, and a little more to show the side.
  const model = new Group();
  model.add(gltf.scene);
  model.rotation.y = CREATURE_FACING + 0.45;
  scene.add(new AmbientLight(0xffffff, 1.4), sun, back, model);
  model.updateMatrixWorld(true);
  const box = new Box3().setFromObject(model);
  const middle = box.getCenter(new Vector3());
  const size = box.getSize(new Vector3());
  const camera = new PerspectiveCamera(30, 1, 0.01, 100);
  const distance = (Math.max(size.x, size.y, size.z) * 0.62) / Math.tan((15 * Math.PI) / 180);
  camera.position.set(middle.x, middle.y + distance * 0.22, middle.z + distance);
  camera.lookAt(middle);
  renderer.render(scene, camera);
  return renderer.domElement.toDataURL();
};
