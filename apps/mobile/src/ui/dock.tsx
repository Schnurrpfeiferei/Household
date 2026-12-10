// What the floating island at the bottom offers for the screen that is open:
// a search field, kind filters and an add button. A screen registers them
// with `useDock`; the shell draws them.

import { createContext, useCallback, useContext, useEffect, useMemo, useRef, useState, type ReactNode } from 'react';

export interface Filter {
  value: string;
  label: string;
}

export interface DockOffer {
  /** Opens the dialog that adds something. */
  onAdd?: () => void;
  /** Label of the search field; no search without it. */
  searchLabel?: string;
  filters?: Filter[];
  /** Names the search button of a screen that only filters. */
  filterLabel?: string;
  /** What the add button is called for a screen reader. */
  addLabel?: string;
  /** The screen's main actions, in a row at the bottom (#155). */
  actions?: DockAction[];
}

export interface DockAction {
  key: string;
  label: string;
  icon?: string;
  primary?: boolean;
  onPress: () => void;
}

interface DockState {
  offer: DockOffer;
  search: string;
  setSearch: (value: string) => void;
  filter: string | null;
  setFilter: (value: string | null) => void;
  register: (offer: DockOffer) => void;
  clear: () => void;
}

const Dock = createContext<DockState | null>(null);

export function DockProvider({ children, value }: { children: ReactNode; value: DockState }) {
  return <Dock.Provider value={value}>{children}</Dock.Provider>;
}

/** The dock's state for the shell, which owns it. */
export function useDockState(): DockState {
  const [offer, setOffer] = useState<DockOffer>({});
  const [search, setSearch] = useState('');
  const [filter, setFilter] = useState<string | null>(null);
  const register = useCallback((next: DockOffer) => setOffer(next), []);
  const clear = useCallback(() => {
    setOffer({});
    setSearch('');
    setFilter(null);
  }, []);
  return useMemo(
    () => ({ offer, search, setSearch, filter, setFilter, register, clear }),
    [offer, search, filter, register, clear],
  );
}

/** Offers the add button, search and filters of the screen; withdrawn when it closes. */
export function useDock(offer: DockOffer): { search: string; filter: string | null } {
  const dock = useContext(Dock);
  const add = useRef(offer.onAdd);
  add.current = offer.onAdd;
  const acts = useRef(offer.actions);
  acts.current = offer.actions;
  const key = JSON.stringify([offer.searchLabel, offer.filters, offer.filterLabel, offer.addLabel, !!offer.onAdd, offer.actions?.map((a) => [a.key, a.label, a.icon, a.primary])]);
  const register = dock?.register;
  const clear = dock?.clear;
  useEffect(() => {
    register?.({
      onAdd: add.current ? () => add.current?.() : undefined,
      searchLabel: offer.searchLabel,
      filters: offer.filters,
      filterLabel: offer.filterLabel,
      addLabel: offer.addLabel,
      actions: offer.actions?.map((a) => ({ ...a, onPress: () => acts.current?.find((b) => b.key === a.key)?.onPress() })),
    });
    return () => clear?.();
    // The key stands for every field that is data.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [key, register, clear]);
  return { search: dock?.search ?? '', filter: dock?.filter ?? null };
}
