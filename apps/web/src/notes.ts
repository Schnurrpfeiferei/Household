// The note screens: the Notes part of Home lists the current space's notes,
// searches, adds, edits and deletes. Everything is decided in the core; this
// draws rows and forwards input. Notes also work without a connection.

import { format, text } from "./shell";
import type { Event, NoteRow, ViewModel } from "./types";

const byId = <T extends HTMLElement>(id: string) => document.getElementById(id) as T;

// The row being edited here. It is a matter of this screen only.
let editing: string | null = null;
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

function editForm(row: NoteRow): HTMLFormElement {
  const form = document.createElement("form");
  form.className = "stack";
  form.noValidate = true;
  form.dataset.note = row.id;
  const fields: [string, string, HTMLInputElement | HTMLTextAreaElement][] = [
    ["notes-field-title", "title", Object.assign(document.createElement("input"), { maxLength: 200, value: row.title ?? "" })],
    ["notes-field-text", "text", Object.assign(document.createElement("textarea"), { rows: 4, maxLength: 20000, value: row.text ?? "" })],
  ];
  for (const [label, name, input] of fields) {
    const field = document.createElement("div");
    field.className = "field";
    const caption = document.createElement("label");
    caption.className = "text-label";
    caption.textContent = text(label);
    input.name = name;
    input.autocomplete = "off";
    input.id = `note-edit-${name}`;
    caption.htmlFor = input.id;
    field.append(caption, input);
    form.append(field);
  }
  const save = document.createElement("button");
  save.type = "submit";
  save.className = "btn small";
  save.textContent = text("notes-save");
  const cancel = button("notes-cancel", text("notes-cancel"), "cancel", row.id);
  const actions = document.createElement("div");
  actions.className = "actions";
  actions.append(save, cancel);
  form.append(actions);
  return form;
}

function item(row: NoteRow): HTMLLIElement {
  const li = document.createElement("li");
  li.className = "note";
  if (editing === row.id) {
    li.append(editForm(row));
    return li;
  }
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
  // A row that is gone, deleted here or elsewhere, ends its editing.
  if (editing !== null && !notes.rows.some((row) => row.id === editing)) editing = null;
  const list = byId("note-list");
  const wanted = JSON.stringify([notes.rows, editing, text("notes-edit")]);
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

export function setUpNotes(sendEvent: (event: Event) => void) {
  send = sendEvent;
  const form = byId<HTMLFormElement>("note-form");
  const title = byId<HTMLInputElement>("note-title");
  const body = byId<HTMLTextAreaElement>("note-text");
  form.addEventListener("submit", (event) => {
    event.preventDefault();
    send({
      type: "add_note",
      title: title.value === "" ? null : title.value,
      text: body.value === "" ? null : body.value,
    });
    // A note that was not saved is explained by the core and kept here.
    if (title.value.trim() !== "" || body.value.trim() !== "") form.reset();
    title.focus();
  });
  byId<HTMLInputElement>("note-search").addEventListener("input", (event) => {
    send({ type: "set_note_search", query: (event.target as HTMLInputElement).value });
  });
  const list = byId("note-list");
  list.addEventListener("click", (event) => {
    const target = (event.target as Element).closest<HTMLElement>("[data-action]");
    if (!target) return;
    const id = target.dataset.note!;
    if (target.dataset.action === "delete") {
      send({ type: "delete_note", id });
    } else if (target.dataset.action === "edit") {
      editing = id;
      drawn = "";
      redraw();
      list.querySelector<HTMLElement>("#note-edit-title")?.focus();
    } else {
      editing = null;
      drawn = "";
      redraw();
      list.querySelector<HTMLElement>(`[data-action="edit"][data-note="${CSS.escape(id)}"]`)?.focus();
    }
  });
  list.addEventListener("submit", (event) => {
    event.preventDefault();
    const form = event.target as HTMLFormElement;
    const field = (name: string) => (form.elements.namedItem(name) as HTMLInputElement).value;
    const [title, body] = [field("title"), field("text")];
    send({
      type: "edit_note",
      id: form.dataset.note!,
      title: title === "" ? null : title,
      text: body === "" ? null : body,
    });
    // Nothing to save keeps the form open; the core says why.
    if (title.trim() !== "" || body.trim() !== "") editing = null;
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
