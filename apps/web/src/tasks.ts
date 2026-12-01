// The task screens: Home lists the current space's tasks and adds one, Today
// lists what is due. Everything is decided in the core; this draws rows and
// forwards input. Tasks also work without a connection.

import { icons } from "./generated/tokens";
import { format, text } from "./shell";
import type { Event, TaskRow, ViewModel } from "./types";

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

export function drawTasks(vm: ViewModel) {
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
  byId("today-empty").hidden = tasks.today.length > 0;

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

export function setUpTasks(send: (event: Event) => void) {
  const form = byId<HTMLFormElement>("task-form");
  const title = byId<HTMLInputElement>("task-title");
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
    // The core reports what is wrong with a task it did not make; one it did
    // make shows at once in the list, so the form can be emptied.
    if (title.value.trim() !== "") form.reset();
    title.focus();
  });
  for (const list of [byId("home-list"), byId("today-list")]) {
    list.addEventListener("click", (event) => {
      const button = (event.target as Element).closest<HTMLElement>("[data-task]");
      if (!button) return;
      send({ type: "set_task_done", id: button.dataset.task!, done: button.dataset.done !== "true" });
    });
  }
}
