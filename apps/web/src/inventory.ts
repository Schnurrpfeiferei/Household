// The home inventory: what the household owns and where it is. Search, add,
// edit and delete. Everything is decided in the core; this draws rows and
// forwards input. The inventory also works without a connection.

import { closeModal, openModal, setUpModal } from "./modal";
import { text } from "./shell";
import type { Event, InventoryRow, ViewModel } from "./types";

const byId = <T extends HTMLElement>(id: string) => document.getElementById(id) as T;

// What the list was last drawn from, so that an unchanged one is left alone and
// keeps the keyboard focus.
let drawn = "";
// The item being edited, if any.
let editing: string | null = null;
let rows: InventoryRow[] = [];
// The form was submitted, and `saved` was this when it was.
let awaiting: number | null = null;
let lastSaved = 0;

function button(visible: string, label: string, attribute: string, id: string): HTMLButtonElement {
  const b = document.createElement("button");
  b.type = "button";
  b.className = "btn quiet small";
  b.setAttribute("aria-label", label);
  b.dataset[attribute] = id;
  b.textContent = visible;
  return b;
}

function drawList(list: HTMLElement, items: InventoryRow[]) {
  if (drawn === JSON.stringify(items)) return;
  drawn = JSON.stringify(items);
  const focused = document.activeElement as HTMLElement | null;
  const keep = focused && list.contains(focused) ? focused.getAttribute("aria-label") : null;
  list.replaceChildren(
    ...items.map((row) => {
      const item = document.createElement("li");
      item.className = "stack";
      const name = document.createElement("p");
      name.className = "text-item";
      name.textContent = row.quantity > 1 ? `${row.name} · ×${row.quantity}` : row.name;
      item.append(name);
      for (const line of [row.place, row.note]) {
        if (!line) continue;
        const p = document.createElement("p");
        p.className = "text-note";
        p.textContent = line;
        item.append(p);
      }
      if (row.waiting) {
        const p = document.createElement("p");
        p.className = "text-meta";
        p.textContent = text("tasks-waiting");
        item.append(p);
      }
      const actions = document.createElement("div");
      actions.className = "actions";
      actions.append(
        button(text("inventory-edit"), row.edit_label, "itemEdit", row.id),
        button(text("inventory-delete"), row.delete_label, "itemDelete", row.id),
      );
      item.append(actions);
      return item;
    }),
  );
  if (keep) list.querySelector<HTMLElement>(`[aria-label="${CSS.escape(keep)}"]`)?.focus();
}

export function drawInventory(vm: ViewModel) {
  const inventory = vm.inventory;
  if (!inventory) return;
  lastSaved = inventory.saved;
  rows = inventory.rows;
  // Accepted: the form can be emptied. Refused: it keeps what was typed, and
  // the core's message says what is wrong.
  if (awaiting !== null && inventory.saved !== awaiting) {
    awaiting = null;
    closeModal(byId<HTMLDialogElement>("item-dialog"));
  }
  const list = byId("item-list");
  drawList(list, inventory.rows);
  list.hidden = inventory.rows.length === 0;
  byId("item-empty").hidden = inventory.rows.length > 0;
  const none = inventory.total === 0;
  byId("item-empty-title").textContent = text(none ? "inventory-empty-title" : "inventory-no-match-title");
  byId("item-empty-note").textContent = text(none ? "inventory-empty-note" : "inventory-no-match-note");
  // The item being edited was deleted elsewhere.
  if (editing !== null && !rows.some((r) => r.id === editing)) closeModal(byId<HTMLDialogElement>("item-dialog"));
}

function stopEditing() {
  editing = null;
  byId<HTMLFormElement>("item-form").reset();
  byId("item-form-heading").dataset.i18n = "inventory-add-heading";
  byId("item-form-heading").textContent = text("inventory-add-heading");
  byId("item-submit").dataset.i18n = "inventory-add";
  byId("item-submit").textContent = text("inventory-add");
}

function startEditing(row: InventoryRow) {
  editing = row.id;
  byId<HTMLInputElement>("item-name").value = row.name;
  byId<HTMLInputElement>("item-place").value = row.place ?? "";
  byId<HTMLInputElement>("item-quantity").value = String(row.quantity);
  byId<HTMLInputElement>("item-note").value = row.note ?? "";
  byId("item-form-heading").dataset.i18n = "inventory-edit-heading";
  byId("item-form-heading").textContent = text("inventory-edit-heading");
  byId("item-submit").dataset.i18n = "inventory-save";
  byId("item-submit").textContent = text("inventory-save");
  openModal(byId<HTMLDialogElement>("item-dialog"));
}

export function openItemAdd() {
  stopEditing();
  openModal(byId<HTMLDialogElement>("item-dialog"));
}

export function setUpInventory(send: (event: Event) => void) {
  const form = byId<HTMLFormElement>("item-form");
  const value = (id: string) => {
    const v = byId<HTMLInputElement>(id).value;
    return v.trim() === "" ? null : v;
  };
  form.addEventListener("submit", (event) => {
    event.preventDefault();
    // Not a whole number: 0 is sent, which the core refuses with its message,
    // rather than a guess being saved.
    const typed = Number(byId<HTMLInputElement>("item-quantity").value);
    const fields = {
      name: byId<HTMLInputElement>("item-name").value,
      place: value("item-place"),
      quantity: Number.isInteger(typed) && typed > 0 ? typed : 0,
      note: value("item-note"),
    };
    send(editing === null ? { type: "add_item", ...fields } : { type: "edit_item", id: editing, ...fields });
    awaiting = lastSaved;
  });
  setUpModal(byId<HTMLDialogElement>("item-dialog"), () => {
    awaiting = null;
    stopEditing();
  });

  byId("item-list").addEventListener("click", (event) => {
    const target = (event.target as Element).closest<HTMLElement>("[data-item-edit], [data-item-delete]");
    if (!target) return;
    if (target.dataset.itemEdit !== undefined) {
      const row = rows.find((r) => r.id === target.dataset.itemEdit);
      if (row) startEditing(row);
    } else {
      send({ type: "delete_item", id: target.dataset.itemDelete! });
    }
  });
}
