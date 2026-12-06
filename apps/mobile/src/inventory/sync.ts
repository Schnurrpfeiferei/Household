// Keeps the inventory on the device and sends its queue to the server. The
// server and the storage are passed in, so that this runs without a network.

import {
  Inventory,
  type CreateItem,
  type Item,
  type ItemFields,
  type ItemsResponse,
  type Request,
} from './store';

export interface InventoryServer {
  items(since: number): Promise<ItemsResponse>;
  createItem(create: CreateItem): Promise<Item>;
  updateItem(id: number, fields: ItemFields): Promise<Item>;
  deleteItem(id: number): Promise<Item>;
}

export interface KeyValueStorage {
  getItem(key: string): Promise<string | null>;
  setItem(key: string, value: string): Promise<void>;
}

/** What a failed request tells us: a status of 0 is no connection at all. */
export interface Failure {
  status: number;
}

/** Whether the server refused a change for good, rather than being unreachable. */
export function isRefusal(error: unknown): boolean {
  const status = (error as Failure | null)?.status;
  return typeof status === 'number' && status >= 400 && status < 500 && status !== 401 && status !== 429;
}

const STORAGE_KEY = 'inventory';

export class InventorySync {
  readonly inventory = new Inventory();
  /** The last request could not reach the server. */
  unreachable = false;
  /** A change was dropped because the server refused it. */
  refusals = 0;
  private running: Promise<void> | null = null;
  private listeners = new Set<() => void>();

  constructor(
    private readonly server: InventoryServer,
    private readonly storage: KeyValueStorage,
  ) {}

  subscribe(listener: () => void): () => void {
    this.listeners.add(listener);
    return () => this.listeners.delete(listener);
  }

  private changed(): void {
    this.listeners.forEach((l) => l());
  }

  /** Loads this device's copy, which belongs to `user` or is dropped. */
  async load(user: number): Promise<void> {
    const saved = await this.storage.getItem(STORAGE_KEY);
    if (saved) {
      try {
        Object.assign(this.inventory.snapshot(), JSON.parse(saved));
      } catch {
        // A damaged copy is the same as none: the server has everything else.
      }
    }
    this.inventory.belongTo(user);
    this.changed();
  }

  async persist(): Promise<void> {
    await this.storage.setItem(STORAGE_KEY, JSON.stringify(this.inventory.snapshot()));
    this.changed();
  }

  /** Sends the queue, then fetches what changed. One run at a time. */
  sync(): Promise<void> {
    this.running ??= this.run().finally(() => {
      this.running = null;
    });
    return this.running;
  }

  private async run(): Promise<void> {
    try {
      for (let request = this.inventory.nextRequest(); request; request = this.inventory.nextRequest()) {
        try {
          const item = await this.send(request);
          this.inventory.sent(item);
        } catch (error) {
          if (!isRefusal(error)) throw error;
          this.inventory.refused();
          this.refusals += 1;
        }
        await this.persist();
      }
      this.inventory.fetched(await this.server.items(this.inventory.since));
      this.unreachable = false;
    } catch {
      this.unreachable = true;
    }
    await this.persist();
  }

  private send(request: Request): Promise<Item> {
    if ('create' in request) return this.server.createItem(request.create);
    if ('update' in request) return this.server.updateItem(request.update.item, request.update.fields);
    return this.server.deleteItem(request.delete.item);
  }
}
