// Every GLB of the avatar carries its own copy of the skeleton. To dress one
// figure, an item's meshes are bound to the body's bones, matched by name.

import { Skeleton, type Object3D, type SkinnedMesh } from 'three';

/** Moves the skinned meshes of `item` onto the skeleton of `rig` and returns them. */
export function bindToRig(item: Object3D, rig: Object3D): SkinnedMesh[] {
  const meshes: SkinnedMesh[] = [];
  item.traverse((o) => {
    if ((o as SkinnedMesh).isSkinnedMesh) meshes.push(o as SkinnedMesh);
  });
  if (meshes.length === 0) throw new Error(`no skinned mesh in ${item.name || 'item'}`);

  for (const mesh of meshes) {
    const bones = mesh.skeleton.bones.map((own) => {
      const shared = rig.getObjectByName(own.name);
      if (!shared) throw new Error(`the rig has no bone ${own.name}`);
      return shared as (typeof mesh.skeleton.bones)[number];
    });
    mesh.bind(new Skeleton(bones, mesh.skeleton.boneInverses), mesh.bindMatrix);
    rig.add(mesh);
  }
  return meshes;
}
