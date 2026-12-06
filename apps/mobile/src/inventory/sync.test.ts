import { describe, expect, it } from 'vitest';

import { InventorySync, type InventoryServer, type KeyValueStorage } from './sync';
import type { Item, Space } from './store';

const personal: Space = { kind: 'personal' };

function memory(): KeyValueStorage & { data: Map<string, string> } {
  const data = new Map<string, string>();
  return {
    data,
    getItem: async (k) => data.get(k) ?? null,
    setItem: async (k, v) => void data.set(k, v),
  };
}

/** A server that can be switched offline or made to refuse. */
function fakeServer() {
  const state = { mode: 'ok' as 'ok' | 'offline' | 'refuse', next: 1, items: [] as Item[] };
  const guard = () => {
    if (state.mode === 'offline') throw { status: 0 };
    if (state.mode === 'refuse') throw { status: 400 };
  };
  const server: InventoryServer = {
    items: async () => {
      guard();
      return { items: state.items, head: state.items.length };
    },
    createItem: async (c) => {
      guard();
      const { key: _key, ...rest } = c;
      const item: Item = { ...rest, id: state.next++, version: state.items.length + 1 };
      state.items.push(item);
      return item;
    },
    updateItem: async (id, fields) => {
      guard();
      const item = { ...state.items.find((i) => i.id === id)!, ...fields, version: 99 } as Item;
      state.items = state.items.map((i) => (i.id === id ? item : i));
      return item;
    },
    deleteItem: async (id) => {
      guard();
      return { ...state.items.find((i) => i.id === id)!, deleted: true, version: 100 };
    },
  };
  return { state, server };
}

const names = (s: InventorySync) =>
  s.inventory.rows(personal, '', true).rows.map((r) => `${r.name}${r.waiting ? '*' : ''}`);

describe('sending changes', () => {
  it('keeps a change made offline, and sends it once the server is back', async () => {
    const { state, server } = fakeServer();
    const sync = new InventorySync(server, memory());
    await sync.load(1);
    state.mode = 'offline';
    sync.inventory.add(personal, { name: 'Drill', quantity: 1 }, 'k1');
    await sync.sync();
    expect(sync.unreachable).toBe(true);
    expect(names(sync)).toEqual(['Drill*']);

    state.mode = 'ok';
    await sync.sync();
    expect(sync.unreachable).toBe(false);
    expect(names(sync)).toEqual(['Drill']);
    expect(state.items).toHaveLength(1);
  });

  it('survives a restart: the queue is read back from the device', async () => {
    const storage = memory();
    const first = new InventorySync(fakeServer().server, storage);
    await first.load(1);
    first.inventory.add(personal, { name: 'Saw', quantity: 2 }, 'k1');
    await first.persist();

    const { state, server } = fakeServer();
    const second = new InventorySync(server, storage);
    await second.load(1);
    expect(names(second)).toEqual(['Saw*']);
    await second.sync();
    expect(state.items.map((i) => i.name)).toEqual(['Saw']);
  });

  it('drops a change the server refuses, and goes on with the next', async () => {
    const { state, server } = fakeServer();
    const sync = new InventorySync(server, memory());
    await sync.load(1);
    state.mode = 'refuse';
    sync.inventory.add(personal, { name: 'Bad', quantity: 1 }, 'k1');
    await sync.sync();
    expect(sync.refusals).toBe(1);
    expect(sync.unreachable).toBe(true); // the fetch was refused too, which is not a reason to keep the change
    expect(sync.inventory.queued).toBe(0);
  });

  it('does not send the same change twice when asked to sync at once', async () => {
    const { state, server } = fakeServer();
    const sync = new InventorySync(server, memory());
    await sync.load(1);
    sync.inventory.add(personal, { name: 'Once', quantity: 1 }, 'k1');
    await Promise.all([sync.sync(), sync.sync()]);
    expect(state.items).toHaveLength(1);
  });

  it("does not show another person's items after signing in as someone else", async () => {
    const storage = memory();
    const a = new InventorySync(fakeServer().server, storage);
    await a.load(1);
    a.inventory.add(personal, { name: 'Private', quantity: 1 }, 'k1');
    await a.persist();
    const b = new InventorySync(fakeServer().server, storage);
    await b.load(2);
    expect(names(b)).toEqual([]);
  });
});
