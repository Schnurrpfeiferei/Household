// The island at the bottom: a search and an add button for the page that is
// open. Which of them show depends on the page; what they do is decided in the
// core, and this only forwards input.

import { text } from "./shell";
import type { Event, HomeSection, ViewModel } from "./types";

const byId = <T extends HTMLElement>(id: string) => document.getElementById(id) as T;

// What "add" does on each page of Home.
export type Openers = Partial<Record<HomeSection, () => void>>;

// Pages whose search is a text, with the label of its field.
const searchLabels: Partial<Record<HomeSection, string>> = {
  contacts: "contacts-search",
  inventory: "inventory-search",
  notes: "notes-search",
};

let openers: Openers = {};
let current: HomeSection | null = null;
let forward: (event: Event) => void = () => {};

function setPanel(open: boolean) {
  byId("search-panel").hidden = !open;
  byId("dock-search").setAttribute("aria-expanded", String(open));
}

export function setUpDock(send: (event: Event) => void, adds: Openers) {
  openers = adds;
  forward = send;
  const button = byId("dock-search");
  const panel = byId("search-panel");
  const input = byId<HTMLInputElement>("dock-search-input");
  button.addEventListener("click", () => {
    setPanel(panel.hidden === true);
    if (!panel.hidden && !input.hidden) input.focus();
  });
  panel.addEventListener("keydown", (event) => {
    if (event.key === "Escape") {
      setPanel(false);
      button.focus();
    }
  });
  byId("dock-add").addEventListener("click", () => {
    if (current) openers[current]?.();
  });
  input.addEventListener("input", () => {
    if (current === "contacts") send({ type: "set_contact_search", query: input.value });
    if (current === "inventory") send({ type: "set_inventory_search", query: input.value });
    if (current === "notes") send({ type: "set_note_search", query: input.value });
  });
}

export function drawDock(vm: ViewModel) {
  const section = vm.destination === "home" ? vm.home_section : null;
  const changed = section !== current;
  // Leaving a page ends its search, so that coming back shows the whole list.
  if (changed && current === "contacts") forward({ type: "set_contact_search", query: "" });
  if (changed && current === "inventory") forward({ type: "set_inventory_search", query: "" });
  if (changed && current === "notes") forward({ type: "set_note_search", query: "" });
  current = section;
  const canAdd = section !== null && openers[section] !== undefined;
  const label = section ? searchLabels[section] : undefined;
  const filters = section === "routines";
  const canSearch = label !== undefined || filters;
  byId("dock-add").hidden = !canAdd;
  byId("dock-search").hidden = !canSearch;
  byId("dock-context").hidden = !canAdd && !canSearch;
  if (changed || !canSearch) setPanel(false);

  const field = byId("dock-search-field");
  field.hidden = label === undefined;
  byId("dock-search-label").textContent = label ? text(label) : "";
  byId("search-filters").hidden = !filters;
  // The notes' query comes back with the view; a contact search keeps what
  // was typed. The text is cleared when the page changes.
  const input = byId<HTMLInputElement>("dock-search-input");
  if (changed) input.value = section === "notes" ? (vm.notes?.search ?? "") : "";
  else if (section === "notes" && document.activeElement !== input) input.value = vm.notes?.search ?? "";
}
