// The flat pictures of the tiles, drawn once from the same models as the figure:
// a new item or colour needs no picture of its own. Web only.

import { AmbientLight, Box3, DirectionalLight, Group, Mesh, OrthographicCamera, Scene, Vector3, WebGLRenderer, type MeshStandardMaterial, type Object3D } from 'three';

import type { Figure } from './AvatarScene';
import { manifest } from './models';

export type Item = (typeof manifest.items)[number];

const SIZE = 192;

export function createThumbnails(figure: Figure) {
  const renderer = new WebGLRenderer({ antialias: true, alpha: true, preserveDrawingBuffer: true });
  renderer.setSize(SIZE, SIZE, false);
  const scene = new Scene();
  const sun = new DirectionalLight(0xffffff, 1.4);
  sun.position.set(2, 3, 4);
  scene.add(new AmbientLight(0xffffff, 1.8), sun);
  const camera = new OrthographicCamera(-1, 1, 1, -1, 0.1, 20);

  /** The item's meshes at rest, off the skeleton, in the item's own colours. */
  const partsOf = (item: Item) => {
    const model = figure.models.find((one) => one.file === item.file);
    return (model?.meshes ?? []).map((mesh, i) => {
      const material = (mesh.material as MeshStandardMaterial).clone();
      material.map = item.texture ? (figure.textures.get(item.texture) ?? null) : (model?.maps[i] ?? null);
      if (material.name === manifest.colors.cloth.material) material.color.set(item.swatch ?? manifest.colors.cloth.default);
      return new Mesh(mesh.geometry, material);
    });
  };

  const shoot = (parts: Mesh[], from: Vector3): string => {
    const group = new Group().add(...parts);
    scene.add(group);
    const box = new Box3().setFromObject(group);
    const middle = box.getCenter(new Vector3());
    const extent = box.getSize(new Vector3());
    const half = Math.max(extent.x, extent.y, extent.z * 0.6) * 0.56;
    Object.assign(camera, { left: -half, right: half, top: half, bottom: -half });
    camera.position.copy(from).normalize().multiplyScalar(5).add(middle);
    camera.lookAt(middle);
    camera.updateProjectionMatrix();
    renderer.render(scene, camera);
    scene.remove(group);
    for (const part of parts) (part.material as MeshStandardMaterial).dispose();
    return renderer.domElement.toDataURL();
  };

  return {
    clothing: (item: Item): string => shoot(partsOf(item), item.slot === 'shoes' ? new Vector3(0.7, 0.6, 1) : new Vector3(0, 0.1, 1)),

    /** A hair style on a head, in the chosen colours. */
    hair: (item: Item, hairColor: string, skin: string, face: Item): string => {
      const head: Mesh[] = [];
      figure.root.getObjectByName(manifest.base.alwaysVisible[1])?.traverse((o: Object3D) => {
        const mesh = o as Mesh;
        if (!mesh.isMesh) return;
        const material = (mesh.material as MeshStandardMaterial).clone();
        material.color.set(skin);
        head.push(new Mesh(mesh.geometry, material));
      });
      const hair = partsOf(item);
      for (const part of hair) (part.material as MeshStandardMaterial).color.set(hairColor);
      return shoot([...head, ...partsOf(face), ...hair], new Vector3(0, 0, 1));
    },

    dispose: () => {
      renderer.dispose();
      renderer.forceContextLoss();
    },
  };
}
