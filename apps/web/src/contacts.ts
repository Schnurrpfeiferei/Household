// The contact list on Home: search, add, edit and delete, and one tap to call
// or write. Everything is decided in the core; this draws rows and forwards
// input. Contacts also work without a connection.

import { closeModal, openModal, setUpModal } from "./modal";
import { text } from "./shell";
import type { ContactRow, Event, ViewModel } from "./types";

const byId = <T extends HTMLElement>(id: string) => document.getElementById(id) as T;

// What the list was last drawn from, so that an unchanged one is left alone and
// keeps the keyboard focus.
let drawn = "";
// The contact being edited, if any.
let editing: string | null = null;
let rows: ContactRow[] = [];
// The form was submitted, and `saved` was this when it was.
let awaiting: number | null = null;
let lastSaved = 0;

function link(href: string, label: string, visible: string): HTMLAnchorElement {
  const a = document.createElement("a");
  a.className = "btn outline small";
  a.href = href;
  // The name starts with the visible word and says whom it is for.
  a.setAttribute("aria-label", label);
  a.textContent = visible;
  return a;
}

function button(visible: string, label: string, attribute: string, id: string): HTMLButtonElement {
  const b = document.createElement("button");
  b.type = "button";
  b.className = "btn quiet small";
  b.setAttribute("aria-label", label);
  b.dataset[attribute] = id;
  b.textContent = visible;
  return b;
}

function drawList(list: HTMLElement, contacts: ContactRow[]) {
  const wanted = JSON.stringify([contacts, text("contacts-call-short")]);
  if (drawn === wanted) return;
  drawn = wanted;
  const focused = document.activeElement as HTMLElement | null;
  const keep = focused && list.contains(focused) ? focused.getAttribute("aria-label") : null;
  list.replaceChildren(
    ...contacts.map((row) => {
      const item = document.createElement("li");
      item.className = "stack";
      const name = document.createElement("p");
      name.className = "text-item";
      name.textContent = row.role ? `${row.name} · ${row.role}` : row.name;
      item.append(name);
      for (const line of [row.phone, row.email, row.note]) {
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
      // Shown only for a filled field.
      if (row.call_link) actions.append(link(row.call_link, row.call_label, text("contacts-call-short")));
      if (row.email_link) actions.append(link(row.email_link, row.email_label, text("contacts-write-short")));
      actions.append(
        button(text("contacts-edit"), row.edit_label, "contactEdit", row.id),
        button(text("contacts-delete"), row.delete_label, "contactDelete", row.id),
      );
      item.append(actions);
      return item;
    }),
  );
  if (keep) list.querySelector<HTMLElement>(`[aria-label="${CSS.escape(keep)}"]`)?.focus();
}

export function drawContacts(vm: ViewModel) {
  const contacts = vm.contacts;
  if (!contacts) return;
  lastSaved = contacts.saved;
  rows = contacts.rows;
  // Accepted: the form can be emptied. Refused: it keeps what was typed, and
  // the core's message says what is wrong.
  if (awaiting !== null && contacts.saved !== awaiting) {
    awaiting = null;
    closeModal(byId<HTMLDialogElement>("contact-dialog"));
  }
  const list = byId("contact-list");
  drawList(list, contacts.rows);
  list.hidden = contacts.rows.length === 0;
  const empty = byId("contact-empty");
  empty.hidden = contacts.rows.length > 0;
  const none = contacts.total === 0;
  byId("contact-empty-title").textContent = text(none ? "contacts-empty-title" : "contacts-no-match-title");
  byId("contact-empty-note").textContent = text(none ? "contacts-empty-note" : "contacts-no-match-note");
  // The contact being edited was deleted elsewhere.
  if (editing !== null && !rows.some((r) => r.id === editing)) closeModal(byId<HTMLDialogElement>("contact-dialog"));
}

function stopEditing() {
  editing = null;
  byId<HTMLFormElement>("contact-form").reset();
  byId("contact-form-heading").dataset.i18n = "contacts-add-heading";
  byId("contact-form-heading").textContent = text("contacts-add-heading");
  byId("contact-submit").dataset.i18n = "contacts-add";
  byId("contact-submit").textContent = text("contacts-add");
}

function startEditing(row: ContactRow) {
  editing = row.id;
  byId<HTMLInputElement>("contact-name").value = row.name;
  byId<HTMLInputElement>("contact-role").value = row.role ?? "";
  byId<HTMLInputElement>("contact-phone").value = row.phone ?? "";
  byId<HTMLInputElement>("contact-email").value = row.email ?? "";
  byId<HTMLInputElement>("contact-note").value = row.note ?? "";
  byId("contact-form-heading").dataset.i18n = "contacts-edit-heading";
  byId("contact-form-heading").textContent = text("contacts-edit-heading");
  byId("contact-submit").dataset.i18n = "contacts-save";
  byId("contact-submit").textContent = text("contacts-save");
  openModal(byId<HTMLDialogElement>("contact-dialog"));
}

export function setUpContacts(send: (event: Event) => void) {
  const form = byId<HTMLFormElement>("contact-form");
  const value = (id: string) => {
    const v = byId<HTMLInputElement>(id).value;
    return v.trim() === "" ? null : v;
  };
  form.addEventListener("submit", (event) => {
    event.preventDefault();
    const fields = {
      name: byId<HTMLInputElement>("contact-name").value,
      role: value("contact-role"),
      phone: value("contact-phone"),
      email: value("contact-email"),
      note: value("contact-note"),
    };
    send(editing === null ? { type: "add_contact", ...fields } : { type: "edit_contact", id: editing, ...fields });
    awaiting = lastSaved;
  });
  setUpModal(byId<HTMLDialogElement>("contact-dialog"), () => {
    awaiting = null;
    stopEditing();
  });
  byId("contact-open").addEventListener("click", () => {
    stopEditing();
    openModal(byId<HTMLDialogElement>("contact-dialog"));
  });
  byId("contact-search").addEventListener("input", (event) => {
    send({ type: "set_contact_search", query: (event.target as HTMLInputElement).value });
  });
  byId("contact-list").addEventListener("click", (event) => {
    const target = (event.target as Element).closest<HTMLElement>("[data-contact-edit], [data-contact-delete]");
    if (!target) return;
    if (target.dataset.contactEdit !== undefined) {
      const row = rows.find((r) => r.id === target.dataset.contactEdit);
      if (row) startEditing(row);
    } else {
      send({ type: "delete_contact", id: target.dataset.contactDelete! });
    }
  });
}
