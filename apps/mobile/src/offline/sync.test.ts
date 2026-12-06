import { describe, expect, it } from 'vitest';

import { Inventory, type Item } from '../features/inventory';
import { personal, type HttpRequest } from './collection';
import { CollectionSync, type KeyValueStorage, type Transport } from './sync';

function memory(): KeyValueStorage {
  const data = new Map<string, string>();
  return { getItem: async (k) => data.get(k) ?? null, setItem: async (k, v) => void data.set(k, v) };
}

/** A server for items that can be switched offline or made to refuse. */
function fakeServer() {
  const state = { mode: 'ok' as 'ok' | 'offline' | 'refuse', next: 1, items: [] as Item[], version: 0 };
  const guard = () => {
    if (state.mode === 'offline') throw { status: 0 };
    if (state.mode === 'refuse') throw { status: 400 };
  };
  const transport: Transport<Item> = {
    list: async () => {
      guard();
      return { items: state.items, head: state.version };
    },
    send: async (request: HttpRequest) => {
      guard();
      const body = request.body as Record<string, unknown>;
      state.version += 1;
      if (request.method === 'POST') {
        const { key: _key, ...rest } = body;
        const item = { ...rest, id: state.next++, version: state.version } as Item;
        state.items.push(item);
        return item;
      }
      const id = Number(request.path.split('/').pop());
      const found = state.items.find((i) => i.id === id)!;
      const item: Item =
        request.method === 'DELETE'
          ? { ...found, deleted: true, version: state.version }
          : { ...found, ...body, version: state.version };
      state.items = state.items.map((i) => (i.id === id ? item : i));
      return item;
    },
  };
  return { state, transport };
}

const names = (s: CollectionSync<Item, never, never> | { collection: Inventory }) =>
  (s.collection as Inventory)
    .rows(personal, '', true)
    .rows.map((r) => `${r.name}${r.waiting ? '*' : ''}`);

function make(transport: Transport<Item>, storage = memory()) {
  const inventory = new Inventory();
  const sync = new CollectionSync('inventory', inventory, transport, storage);
  return { inventory, sync, storage };
}

describe('sending changes', () => {
  it('keeps a change made offline, and sends it once the server is back', async () => {
    const { state, transport } = fakeServer();
    const { inventory, sync } = make(transport);
    await sync.load(1);
    state.mode = 'offline';
    inventory.add(personal, { name: 'Drill', quantity: 1 }, 'k1');
    await sync.sync();
    expect(sync.unreachable).toBe(true);
    expect(names({ collection: inventory })).toEqual(['Drill*']);

    state.mode = 'ok';
    await sync.sync();
    expect(sync.unreachable).toBe(false);
    expect(names({ collection: inventory })).toEqual(['Drill']);
    expect(state.items).toHaveLength(1);
  });

  it('survives a restart: the queue is read back from the device', async () => {
    const storage = memory();
    const first = make(fakeServer().transport, storage);
    await first.sync.load(1);
    first.inventory.add(personal, { name: 'Saw', quantity: 2 }, 'k1');
    await first.sync.persist();

    const { state, transport } = fakeServer();
    const second = make(transport, storage);
    await second.sync.load(1);
    expect(names({ collection: second.inventory })).toEqual(['Saw*']);
    await second.sync.sync();
    expect(state.items.map((i) => i.name)).toEqual(['Saw']);
  });

  it('drops a change the server refuses, and does not keep trying it', async () => {
    const { state, transport } = fakeServer();
    const { inventory, sync } = make(transport);
    await sync.load(1);
    state.mode = 'refuse';
    inventory.add(personal, { name: 'Bad', quantity: 1 }, 'k1');
    await sync.sync();
    expect(sync.refusals).toBe(1);
    expect(inventory.queued).toBe(0);
  });

  it('does not send the same change twice when asked to sync at once', async () => {
    const { state, transport } = fakeServer();
    const { inventory, sync } = make(transport);
    await sync.load(1);
    inventory.add(personal, { name: 'Once', quantity: 1 }, 'k1');
    await Promise.all([sync.sync(), sync.sync()]);
    expect(state.items).toHaveLength(1);
  });

  it("does not show another person's things after signing in as someone else", async () => {
    const storage = memory();
    const a = make(fakeServer().transport, storage);
    await a.sync.load(1);
    a.inventory.add(personal, { name: 'Private', quantity: 1 }, 'k1');
    await a.sync.persist();
    const b = make(fakeServer().transport, storage);
    await b.sync.load(2);
    expect(names({ collection: b.inventory })).toEqual([]);
  });
});
