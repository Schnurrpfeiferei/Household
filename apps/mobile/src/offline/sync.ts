// Keeps a collection on the device and sends its queue to the server. The
// server and the storage are passed in, so that this runs without a network.

import type { Collection, Creation, Entity, HttpRequest, ListResponse, Snapshot } from './collection';

export interface Transport<E> {
  list(since: number): Promise<ListResponse<E>>;
  send(request: HttpRequest): Promise<E>;
}

export interface KeyValueStorage {
  getItem(key: string): Promise<string | null>;
  setItem(key: string, value: string): Promise<void>;
}

/** Whether the server refused a change for good, rather than being unreachable. */
export function isRefusal(error: unknown): boolean {
  const status = (error as { status?: unknown } | null)?.status;
  return typeof status === 'number' && status >= 400 && status < 500 && status !== 401 && status !== 429;
}

export class CollectionSync<E extends Entity, C extends Creation, O> {
  /** The last request could not reach the server. */
  unreachable = false;
  /** How many changes were dropped because the server refused them. */
  refusals = 0;
  private running: Promise<void> | null = null;
  private listeners = new Set<() => void>();

  constructor(
    readonly name: string,
    readonly collection: Collection<E, C, O>,
    private readonly transport: Transport<E>,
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
    const saved = await this.storage.getItem(this.name);
    if (saved) {
      try {
        this.collection.restore(JSON.parse(saved) as Snapshot<E, C, O>);
      } catch {
        // A damaged copy is the same as none: the server has everything else.
      }
    }
    this.collection.belongTo(user);
    this.changed();
  }

  async persist(): Promise<void> {
    await this.storage.setItem(this.name, JSON.stringify(this.collection.snapshot()));
    this.changed();
  }

  /** Saves, then sends the queue and fetches what changed. One run at a time. */
  sync(): Promise<void> {
    this.running ??= this.run().finally(() => {
      this.running = null;
    });
    return this.running;
  }

  private async run(): Promise<void> {
    const { collection } = this;
    try {
      for (let next = collection.next(); next; next = collection.next()) {
        try {
          collection.sent(await this.transport.send(collection.request(next)));
        } catch (error) {
          if (!isRefusal(error)) throw error;
          collection.refused();
          this.refusals += 1;
        }
        await this.persist();
      }
      collection.fetched(await this.transport.list(collection.since));
      this.unreachable = false;
    } catch {
      this.unreachable = true;
    }
    await this.persist();
  }
}
