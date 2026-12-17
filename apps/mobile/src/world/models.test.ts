import { Box3, BoxGeometry, Group, Mesh, Vector3 } from 'three';
import { describe, expect, it, vi } from 'vitest';

// The list of files needs Metro; the fitting does not.
vi.mock('./modelFiles', () => ({ MODELS: {}, uri: String, hasWorldModel: () => false }));
const { placed } = await import('./models');

const block = (x: number, y: number, z: number) => {
  const root = new Group();
  root.add(new Mesh(new BoxGeometry(x, y, z)));
  return root;
};
const sizeOf = (o: Group | ReturnType<typeof placed>) => new Box3().setFromObject(o).getSize(new Vector3());

describe('placed world models', () => {
  it('scales to a height and stands on the ground, centred', () => {
    const model = block(2, 4, 1);
    model.position.set(5, 3, -2);
    const fitted = placed(model, { height: 2 });
    const box = new Box3().setFromObject(fitted);
    expect(box.max.y - box.min.y).toBeCloseTo(2);
    expect(box.min.y).toBeCloseTo(0);
    expect((box.min.x + box.max.x) / 2).toBeCloseTo(0);
    expect((box.min.z + box.max.z) / 2).toBeCloseTo(0);
  });

  it('fits a footprint without stretching, unless asked', () => {
    expect(sizeOf(placed(block(2, 1, 1), { width: 1, depth: 1 })).toArray()).toEqual([1, 0.5, 0.5].map((n) => expect.closeTo(n)));
    expect(sizeOf(placed(block(2, 1, 1), { width: 3, depth: 2, height: 0.1 }, 0, true)).toArray()).toEqual([3, 0.1, 2].map((n) => expect.closeTo(n)));
  });

  it('turns a model whose front looks along +x so that it looks along +z', () => {
    const sofa = block(1, 1, 3);
    sofa.userData.facing = -Math.PI / 2;
    const size = sizeOf(placed(sofa, { width: 3, depth: 1 }));
    expect(size.x).toBeCloseTo(3);
    expect(size.z).toBeCloseTo(1);
  });
});
