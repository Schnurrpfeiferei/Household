// The note screens: the Notes part of Home lists the current space's notes,
// searches, adds, edits and deletes. Everything is decided in the core; this
// draws rows and forwards input. Notes also work without a connection.

import { closeModal, openModal, setUpModal } from "./modal";
import { format, text } from "./shell";
import type { Event, NoteRow, ViewModel } from "./types";

const byId = <T extends HTMLElement>(id: string) => document.getElementById(id) as T;

// The row being edited here. It is a matter of this screen only.
let editing: string | null = null;
let rows: NoteRow[] = [];
// What the list was last drawn from, so that an unchanged one is left alone
// and keeps the keyboard focus.
let drawn = "";
let send: (event: Event) => void = () => {};

function button(label: string, name: string, action: string, id: string): HTMLButtonElement {
  const element = document.createElement("button");
  element.type = "button";
  element.className = "btn quiet small";
  element.textContent = text(label);
  element.setAttribute("aria-label", name);
  element.dataset.action = action;
  element.dataset.note = id;
  return element;
}

function item(row: NoteRow): HTMLLIElement {
  const li = document.createElement("li");
  li.className = "note";
  const heading = document.createElement("p");
  heading.className = "text-item";
  heading.textContent = row.heading;
  li.append(heading);
  if (row.snippet) {
    const snippet = document.createElement("p");
    snippet.className = "text-note snippet";
    snippet.textContent = row.snippet;
    li.append(snippet);
  }
  const meta = document.createElement("p");
  meta.className = "text-meta";
  meta.textContent = [row.created_text, row.waiting ? text("notes-waiting") : ""]
    .filter((part) => part !== "")
    .join(" · ");
  const actions = document.createElement("div");
  actions.className = "actions";
  actions.append(
    button("notes-edit", format("notes-edit-label", { heading: row.heading }), "edit", row.id),
    button("notes-delete", format("notes-delete-label", { heading: row.heading }), "delete", row.id),
  );
  li.append(meta, actions);
  return li;
}

export function drawNotes(vm: ViewModel) {
  const notes = vm.notes;
  if (!notes) return;
  rows = notes.rows;
  // A note that is gone, deleted here or elsewhere, ends its editing.
  if (editing !== null && !notes.rows.some((row) => row.id === editing)) {
    closeModal(byId<HTMLDialogElement>("note-dialog"));
  }
  const list = byId("note-list");
  const wanted = JSON.stringify([notes.rows, text("notes-edit")]);
  if (drawn !== wanted) {
    drawn = wanted;
    const focused = document.activeElement as HTMLElement | null;
    const keep = focused && list.contains(focused) ? [focused.dataset.action, focused.dataset.note] : [];
    list.replaceChildren(...notes.rows.map(item));
    const [action, id] = keep;
    if (action && id) {
      list
        .querySelector<HTMLElement>(`[data-action="${CSS.escape(action)}"][data-note="${CSS.escape(id)}"]`)
        ?.focus();
    }
  }
  list.hidden = notes.rows.length === 0;
  const empty = byId("note-empty");
  empty.hidden = notes.rows.length > 0;
  const [title, note] = notes.searching
    ? ["notes-no-match-title", "notes-no-match-note"]
    : ["notes-empty-title", "notes-empty-note"];
  const [first, second] = [empty.children[0], empty.children[1]];
  if (first) first.textContent = text(title);
  if (second) second.textContent = text(note);
}

function stopEditing() {
  editing = null;
  byId<HTMLFormElement>("note-form").reset();
  byId("note-form-heading").textContent = text("notes-add-heading");
  byId("note-submit").textContent = text("notes-add");
}

export function setUpNotes(sendEvent: (event: Event) => void) {
  send = sendEvent;
  const dialog = byId<HTMLDialogElement>("note-dialog");
  const form = byId<HTMLFormElement>("note-form");
  const title = byId<HTMLInputElement>("note-title");
  const body = byId<HTMLTextAreaElement>("note-text");
  setUpModal(dialog, stopEditing);
  byId("note-open").addEventListener("click", () => {
    stopEditing();
    openModal(dialog);
  });
  form.addEventListener("submit", (event) => {
    event.preventDefault();
    const fields = {
      title: title.value === "" ? null : title.value,
      text: body.value === "" ? null : body.value,
    };
    send(editing === null ? { type: "add_note", ...fields } : { type: "edit_note", id: editing, ...fields });
    // A note that was not saved is explained by the core and kept here.
    if (title.value.trim() !== "" || body.value.trim() !== "") closeModal(dialog);
  });
  byId<HTMLInputElement>("note-search").addEventListener("input", (event) => {
    send({ type: "set_note_search", query: (event.target as HTMLInputElement).value });
  });
  byId("note-list").addEventListener("click", (event) => {
    const target = (event.target as Element).closest<HTMLElement>("[data-action]");
    if (!target) return;
    const id = target.dataset.note!;
    if (target.dataset.action === "delete") {
      send({ type: "delete_note", id });
    } else if (target.dataset.action === "edit") {
      const row = rows.find((r) => r.id === id);
      if (!row) return;
      editing = id;
      title.value = row.title ?? "";
      body.value = row.text ?? "";
      byId("note-form-heading").textContent = text("notes-edit-heading");
      byId("note-submit").textContent = text("notes-save");
      openModal(dialog);
    }
  });
}

// The last view model, to draw again after a change made only here.
let last: ViewModel | null = null;
export function rememberForNotes(vm: ViewModel) {
  last = vm;
}
function redraw() {
  if (last) drawNotes(last);
}
