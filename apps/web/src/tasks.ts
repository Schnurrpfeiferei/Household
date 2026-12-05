// The task screens: Home lists the current space's tasks and adds one, Today
// lists what is due. Everything is decided in the core; this draws rows and
// forwards input. Tasks also work without a connection.

import { icons } from "./generated/tokens";
import { closeModal, confirmModal, openModal, setUpModal } from "./modal";
import { format, text } from "./shell";
import type { Event, RepeatKind, RoutineRow, TaskRow, ViewModel } from "./types";

const byId = <T extends HTMLElement>(id: string) => document.getElementById(id) as T;

// Name of the last list drawn, so that an unchanged one is left alone and
// keeps the keyboard focus.
const drawn = new Map<string, string>();

function tick(): SVGSVGElement {
  const svg = document.createElementNS("http://www.w3.org/2000/svg", "svg");
  const path = document.createElementNS("http://www.w3.org/2000/svg", "path");
  path.setAttribute("d", icons.tick);
  svg.setAttribute("viewBox", "0 0 24 24");
  svg.setAttribute("aria-hidden", "true");
  svg.append(path);
  return svg;
}

function meta(row: TaskRow): string[] {
  const parts: string[] = [];
  if (row.overdue) parts.push(text("tasks-overdue"));
  if (row.due_text) parts.push(format("tasks-due", { date: row.due_text }));
  if (row.assignee) parts.push(format("tasks-for", { name: row.assignee }));
  if (row.waiting) parts.push(text("tasks-waiting"));
  return parts;
}

function drawList(list: HTMLElement, rows: TaskRow[], showSpace: boolean) {
  const wanted = JSON.stringify([rows, showSpace]);
  if (drawn.get(list.id) === wanted) return;
  drawn.set(list.id, wanted);
  const focused = document.activeElement as HTMLElement | null;
  const keep = focused && list.contains(focused) ? focused.dataset.task : undefined;
  list.replaceChildren(
    ...rows.map((row) => {
      const item = document.createElement("li");
      const button = document.createElement("button");
      button.type = "button";
      button.className = "check";
      button.dataset.task = row.id;
      button.dataset.done = String(row.done);
      button.setAttribute("role", "checkbox");
      button.setAttribute("aria-checked", String(row.done));
      // The label starts with the visible title and says what ticking does.
      button.setAttribute("aria-label", row.toggle_label);
      const box = document.createElement("span");
      box.className = "box";
      box.append(tick());
      const what = document.createElement("span");
      what.className = "what";
      what.textContent = row.title;
      button.append(box, what);
      const details = [...(showSpace ? [row.space] : []), ...meta(row)];
      if (details.length > 0) {
        const note = document.createElement("span");
        note.className = row.overdue ? "text-meta overdue" : "text-meta";
        note.textContent = details.join(" · ");
        button.append(note);
      }
      item.append(button);
      if (row.note) {
        const extra = document.createElement("p");
        extra.className = "text-note";
        extra.textContent = row.note;
        item.append(extra);
      }
      return item;
    }),
  );
  if (keep) list.querySelector<HTMLElement>(`[data-task="${CSS.escape(keep)}"]`)?.focus();
}

const kinds: RepeatKind[] = ["chore", "maintenance", "plant", "pet"];

const svgIcon = (path: string): SVGSVGElement => {
  const svg = document.createElementNS("http://www.w3.org/2000/svg", "svg");
  const d = document.createElementNS("http://www.w3.org/2000/svg", "path");
  d.setAttribute("d", path);
  svg.setAttribute("viewBox", "0 0 24 24");
  svg.setAttribute("aria-hidden", "true");
  svg.append(d);
  return svg;
};

// An icon button; its name says what it does and to which task.
function iconAction(icon: string, name: string, row: RoutineRow, what: string): HTMLButtonElement {
  const button = document.createElement("button");
  button.type = "button";
  button.className = what === "delete" ? "icon-action danger" : "icon-action";
  button.append(svgIcon(icon));
  button.setAttribute("aria-label", name);
  button.dataset.routine = row.id;
  button.dataset.action = what;
  return button;
}

// The large round control: an empty circle that becomes a checkmark, or a
// checkmark that takes the check back.
function roundControl(row: RoutineRow): HTMLElement {
  if (!row.due_now && !row.can_undo) {
    const space = document.createElement("span");
    space.className = "round-space";
    return space;
  }
  const button = document.createElement("button");
  button.type = "button";
  button.className = "round";
  button.dataset.routine = row.id;
  button.dataset.action = row.due_now ? "check" : "undo";
  button.dataset.state = row.due_now ? "open" : "done";
  button.setAttribute("aria-label", row.due_now ? row.check_label : row.undo_label);
  button.append(svgIcon(icons.tick));
  return button;
}

function drawRoutines(list: HTMLElement, rows: RoutineRow[], showSpace: boolean, actions: boolean) {
  const wanted = JSON.stringify([rows, showSpace, actions, language()]);
  if (drawn.get(list.id) === wanted) return;
  drawn.set(list.id, wanted);
  const focused = document.activeElement as HTMLElement | null;
  const keep =
    focused && list.contains(focused)
      ? `${focused.dataset.routine}|${focused.dataset.action}`
      : undefined;
  list.replaceChildren(
    ...rows.map((row) => {
      const item = document.createElement("li");
      const box = document.createElement("div");
      box.className = "routine";
      box.dataset.kind = row.kind;
      const body = document.createElement("div");
      body.className = "routine-body";
      const title = document.createElement("span");
      title.className = "what";
      title.textContent = row.title;
      const kind = document.createElement("span");
      kind.className = "chip kind";
      kind.textContent = row.kind_label;
      const late = document.createElement("span");
      late.className = row.late_days > 0 ? "text-meta late" : "text-meta";
      late.textContent = [...(showSpace ? [row.space] : []), row.status_text, row.every_text].join(" · ");
      const last = document.createElement("span");
      last.className = "text-meta";
      last.textContent = [row.checked_text, ...(row.waiting ? [text("tasks-waiting")] : [])].join(" · ");
      body.append(kind, title, late, last);
      if (row.note) {
        const extra = document.createElement("p");
        extra.className = "text-note";
        extra.textContent = row.note;
        body.append(extra);
      }
      box.append(roundControl(row), body);
      if (actions) {
        const buttons = document.createElement("div");
        buttons.className = "routine-actions";
        buttons.append(
          iconAction(icons.edit, row.edit_label, row, "edit"),
          iconAction(icons.trash, row.delete_label, row, "delete"),
        );
        box.append(buttons);
      }
      item.append(box);
      return item;
    }),
  );
  if (keep) {
    const [id = "", what = ""] = keep.split("|");
    list
      .querySelector<HTMLElement>(`[data-routine="${CSS.escape(id)}"][data-action="${what}"]`)
      ?.focus();
  }
}

// What the routine form was last drawn for, and the row being edited.
let editing: RoutineRow | null = null;
let rowsNow: RoutineRow[] = [];

function language(): string {
  return document.documentElement.lang;
}

function drawKinds(select: HTMLSelectElement) {
  const wanted = language();
  if (select.dataset.drawn === wanted) return;
  select.dataset.drawn = wanted;
  const chosen = select.value;
  select.replaceChildren(...kinds.map((k) => new Option(text(`routine-kind-${k}`), k)));
  select.value = chosen || "chore";
}

function drawFilter(box: HTMLElement, current: RepeatKind | null, send: (event: Event) => void) {
  const wanted = JSON.stringify([current, language()]);
  if (box.dataset.drawn === wanted) return;
  box.dataset.drawn = wanted;
  const focused = document.activeElement as HTMLElement | null;
  const keep = focused && box.contains(focused) ? focused.dataset.kind : undefined;
  const choices: [RepeatKind | null, string][] = [
    [null, "routine-filter-all"],
    ["chore", "routine-filter-chore"],
    ["maintenance", "routine-filter-maintenance"],
    ["plant", "routine-filter-plant"],
    ["pet", "routine-filter-pet"],
  ];
  box.replaceChildren(
    ...choices.map(([kind, key]) => {
      const button = document.createElement("button");
      button.type = "button";
      button.className = "btn outline small";
      button.dataset.kind = kind ?? "";
      button.setAttribute("aria-pressed", String(kind === current));
      button.textContent = text(key);
      button.addEventListener("click", () => send({ type: "set_routine_filter", kind }));
      return button;
    }),
  );
  if (keep !== undefined) box.querySelector<HTMLElement>(`[data-kind="${keep}"]`)?.focus();
}

function stopEditing() {
  editing = null;
  byId<HTMLFormElement>("routine-form").reset();
  byId("routine-form-heading").textContent = text("routine-add-heading");
  byId("routine-submit").textContent = text("routine-add");
}

export function drawTasks(vm: ViewModel, send: (event: Event) => void) {
  const tasks = vm.tasks;
  const sync = byId("sync");
  sync.hidden = !tasks || tasks.sync.text === "";
  const words = tasks?.sync.text ?? "";
  if (sync.textContent !== words) sync.textContent = words;
  sync.dataset.offline = String(tasks?.sync.offline ?? false);
  if (!tasks) return;

  drawList(byId("home-list"), tasks.home, false);
  drawList(byId("today-list"), tasks.today, true);
  byId("home-list").hidden = tasks.home.length === 0;
  byId("home-empty").hidden = tasks.home.length > 0;
  byId("today-list").hidden = tasks.today.length === 0;
  byId("today-empty").hidden = tasks.today.length > 0 || tasks.routines_today.length > 0;

  rowsNow = tasks.routines;
  drawRoutines(byId("routines-today-list"), tasks.routines_today, true, false);
  byId("routines-today-list").hidden = tasks.routines_today.length === 0;
  const todo = tasks.routines.filter((r) => r.due_now);
  const later = tasks.routines.filter((r) => !r.due_now);
  drawRoutines(byId("routine-todo-list"), todo, false, true);
  drawRoutines(byId("routine-later-list"), later, false, true);
  byId("routine-todo-list").hidden = todo.length === 0;
  byId("routine-todo-empty").hidden = todo.length > 0;
  byId("routine-later-list").hidden = later.length === 0;
  byId("routine-later-empty").hidden = later.length > 0;
  drawKinds(byId<HTMLSelectElement>("routine-kind"));
  drawFilter(byId("routine-filter"), tasks.routine_filter, send);
  // The task being edited was deleted elsewhere.
  if (editing && !tasks.routines.some((r) => r.id === editing!.id)) closeModal(byId<HTMLDialogElement>("routine-dialog"));

  // Only a household's tasks can be given to someone.
  const field = byId("task-assignee-field");
  field.hidden = tasks.assignees.length === 0;
  const select = byId<HTMLSelectElement>("task-assignee");
  const wanted = JSON.stringify([tasks.assignees, text("tasks-assignee-nobody")]);
  if (select.dataset.drawn !== wanted) {
    select.dataset.drawn = wanted;
    const chosen = select.value;
    const none = new Option(text("tasks-assignee-nobody"), "");
    select.replaceChildren(none, ...tasks.assignees.map((a) => new Option(a.name, String(a.id))));
    select.value = tasks.assignees.some((a) => String(a.id) === chosen) ? chosen : "";
  }
}

// The circle turns into a checkmark, then the card leaves, and only then is
// the change sent, so the list does not jump while it is being watched.
const checkMs = 400;
const leaveMs = 240;
const reduced = () => window.matchMedia("(prefers-reduced-motion: reduce)").matches;

function checkWithAnimation(button: HTMLButtonElement, done: () => void) {
  if (reduced()) {
    done();
    return;
  }
  button.disabled = true;
  button.dataset.state = "done";
  const card = button.closest<HTMLElement>(".routine");
  setTimeout(() => {
    card?.classList.add("leaving");
    setTimeout(done, leaveMs);
  }, checkMs);
}

export const openTaskAdd = () => openModal(byId<HTMLDialogElement>("task-dialog"));
export function openRoutineAdd() {
  stopEditing();
  openModal(byId<HTMLDialogElement>("routine-dialog"));
}

export function setUpTasks(send: (event: Event) => void) {
  const dialog = byId<HTMLDialogElement>("task-dialog");
  const form = byId<HTMLFormElement>("task-form");
  const title = byId<HTMLInputElement>("task-title");
  setUpModal(dialog, () => form.reset());
  form.addEventListener("submit", (event) => {
    event.preventDefault();
    const note = byId<HTMLInputElement>("task-note").value;
    const due = byId<HTMLInputElement>("task-due").value;
    const assignee = byId<HTMLSelectElement>("task-assignee").value;
    send({
      type: "add_task",
      title: title.value,
      note: note === "" ? null : note,
      due: due === "" ? null : due,
      assignee: assignee === "" ? null : Number(assignee),
    });
    // The core reports what is wrong with a task it did not make and the
    // dialog stays open; one it did make shows at once in the list.
    if (title.value.trim() !== "") closeModal(dialog);
  });

  const routineDialog = byId<HTMLDialogElement>("routine-dialog");
  const routineForm = byId<HTMLFormElement>("routine-form");
  setUpModal(routineDialog, stopEditing);
  routineForm.addEventListener("submit", (event) => {
    event.preventDefault();
    const note = byId<HTMLInputElement>("routine-note").value;
    const fields = {
      title: byId<HTMLInputElement>("routine-title").value,
      note: note === "" ? null : note,
      kind: byId<HTMLSelectElement>("routine-kind").value as RepeatKind,
      // Not a number is not guessed at: 0 is refused by the core.
      every_days: Number(byId<HTMLInputElement>("routine-every").value) || 0,
    };
    if (editing) {
      send({ type: "update_routine", id: editing.id, ...fields });
    } else {
      send({ type: "add_routine", ...fields });
    }
    // A refusal shows as the error and the dialog stays open, so that what
    // was entered can be fixed.
    if (fields.title.trim() !== "" && fields.every_days >= 1 && fields.every_days <= 365) {
      closeModal(routineDialog);
    }
  });
  for (const id of ["routine-todo-list", "routine-later-list", "routines-today-list"]) {
    byId(id).addEventListener("click", (event) => {
      const button = (event.target as Element).closest<HTMLButtonElement>("[data-routine]");
      if (!button) return;
      const routine = button.dataset.routine!;
      switch (button.dataset.action) {
        case "check":
          checkWithAnimation(button, () => send({ type: "check_routine", id: routine }));
          break;
        case "undo":
          send({ type: "uncheck_routine", id: routine });
          break;
        case "delete": {
          const row = rowsNow.find((r) => r.id === routine);
          if (!row) break;
          confirmModal(format("routine-delete-title", { title: row.title }), () =>
            send({ type: "delete_task", id: routine }),
          );
          break;
        }
        case "edit": {
          const row = rowsNow.find((r) => r.id === routine);
          if (!row) break;
          editing = row;
          byId<HTMLInputElement>("routine-title").value = row.title;
          byId<HTMLInputElement>("routine-note").value = row.note ?? "";
          byId<HTMLSelectElement>("routine-kind").value = row.kind;
          byId<HTMLInputElement>("routine-every").value = String(row.every_days);
          byId("routine-form-heading").textContent = text("routine-edit-heading");
          byId("routine-submit").textContent = text("routine-save");
          openModal(routineDialog);
          break;
        }
      }
    });
  }
  for (const list of [byId("home-list"), byId("today-list")]) {
    list.addEventListener("click", (event) => {
      const button = (event.target as Element).closest<HTMLElement>("[data-task]");
      if (!button) return;
      send({ type: "set_task_done", id: button.dataset.task!, done: button.dataset.done !== "true" });
    });
  }
}
