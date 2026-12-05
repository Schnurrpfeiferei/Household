// The calendar: a month starting on Monday on the Home screen, and today's and
// tomorrow's entries on Today. Everything is decided in the core; this draws
// the view model and forwards input. Colour is never the only sign: every
// entry is listed with its title and the colour's name.

import { icons } from "./generated/tokens";
import { closeModal, openModal, setUpModal } from "./modal";
import { format, text } from "./shell";
import type { CalendarView, EntryRow, Event, ViewModel } from "./types";

const byId = <T extends HTMLElement>(id: string) => document.getElementById(id) as T;

// What each list or grid showed last, so that an unchanged one is left alone
// and keeps the keyboard focus.
const drawn = new Map<string, string>();

// The entry being changed, if any.
let editing: string | null = null;

const GRID = "month-grid";

// The visible word of each action and the name that also says which entry.
const ACTIONS = {
  edit: ["calendar-edit", "calendar-edit-label"],
  delete: ["calendar-delete", "calendar-delete-label"],
} as const;

const dot = (color: string) => `var(--${color})`;

function drawEntries(list: HTMLElement, rows: EntryRow[], withDay: boolean) {
  const wanted = JSON.stringify([rows, withDay, text(ACTIONS.edit[0])]);
  if (drawn.get(list.id) === wanted) return;
  drawn.set(list.id, wanted);
  const focused = document.activeElement as HTMLElement | null;
  const keep = focused && list.contains(focused) ? focused.dataset.entry + (focused.dataset.act ?? "") : undefined;
  list.replaceChildren(
    ...rows.map((row) => {
      const item = document.createElement("li");
      const swatch = document.createElement("span");
      swatch.className = "swatch";
      swatch.style.setProperty("--dot", dot(row.color));
      swatch.setAttribute("aria-hidden", "true");
      const what = document.createElement("span");
      what.className = "what";
      what.textContent = row.title;
      const details = document.createElement("span");
      details.className = "text-meta";
      details.textContent = [
        row.color_name,
        ...(withDay && row.day_text ? [row.day_text] : []),
        row.space,
        format("calendar-by", { name: row.owner }),
        ...(row.waiting ? [text("tasks-waiting")] : []),
      ].join(" · ");
      item.append(swatch, what, details);
      if (list.dataset.actions === "true") {
        for (const act of ["edit", "delete"] as const) {
          const button = document.createElement("button");
          button.type = "button";
          button.className = "btn quiet small";
          button.dataset.entry = row.id;
          button.dataset.act = act;
          const [label, named] = ACTIONS[act];
          button.textContent = text(label);
          // The name starts with the visible label and says which entry.
          button.setAttribute("aria-label", format(named, { title: row.title }));
          item.append(button);
        }
      }
      return item;
    }),
  );
  if (keep) {
    list
      .querySelector<HTMLElement>(`[data-entry="${CSS.escape(keep.replace(/(edit|delete)$/, ""))}"][data-act="${keep.endsWith("edit") ? "edit" : "delete"}"]`)
      ?.focus();
  }
}

function drawGrid(calendar: CalendarView) {
  const wanted = JSON.stringify(calendar.cells) + calendar.weekdays.join();
  if (drawn.get(GRID) !== wanted) {
    drawn.set(GRID, wanted);
    const focused = document.activeElement as HTMLElement | null;
    const keep = focused?.closest("#cal-weeks") ? focused.dataset.day : undefined;
    byId("cal-weekdays").replaceChildren(
      ...calendar.weekdays.map((name) => {
        const th = document.createElement("th");
        th.scope = "col";
        th.className = "text-meta";
        th.textContent = name;
        return th;
      }),
    );
    const rows: HTMLElement[] = [];
    for (let i = 0; i < calendar.cells.length; i += 7) {
      const tr = document.createElement("tr");
      for (const cell of calendar.cells.slice(i, i + 7)) {
        const td = document.createElement("td");
        const button = document.createElement("button");
        button.type = "button";
        button.className = "cal-day";
        button.dataset.day = cell.day;
        button.dataset.inMonth = String(cell.in_month);
        button.dataset.today = String(cell.today);
        button.setAttribute("aria-pressed", String(cell.selected));
        // The visible number comes first in the name.
        button.setAttribute("aria-label", `${cell.number}. ${cell.label}`);
        if (cell.today) button.setAttribute("aria-current", "date");
        const number = document.createElement("span");
        number.className = "num";
        number.setAttribute("aria-hidden", "true");
        number.textContent = cell.number;
        const marks = document.createElement("span");
        marks.className = "marks";
        marks.setAttribute("aria-hidden", "true");
        for (const color of cell.markers) {
          const mark = document.createElement("span");
          mark.className = "dot";
          mark.style.setProperty("--dot", dot(color));
          marks.append(mark);
        }
        if (cell.more > 0) {
          const more = document.createElement("span");
          more.className = "more";
          more.textContent = `+${cell.more}`;
          marks.append(more);
        }
        button.append(number, marks);
        td.append(button);
        tr.append(td);
      }
      rows.push(tr);
    }
    byId("cal-weeks").replaceChildren(...rows);
    if (keep) byId("cal-weeks").querySelector<HTMLElement>(`[data-day="${keep}"]`)?.focus();
  }
}

function drawForm(calendar: CalendarView) {
  const color = byId<HTMLSelectElement>("cal-color");
  const colors = JSON.stringify(calendar.colors);
  if (color.dataset.drawn !== colors) {
    color.dataset.drawn = colors;
    const chosen = color.value;
    color.replaceChildren(...calendar.colors.map((c) => new Option(c.name, c.id)));
    color.value = calendar.colors.some((c) => c.id === chosen) ? chosen : (calendar.colors[0]?.id ?? "");
  }
  const space = byId<HTMLSelectElement>("cal-space");
  const spaces = JSON.stringify(calendar.spaces);
  if (space.dataset.drawn !== spaces) {
    space.dataset.drawn = spaces;
    const chosen = space.value;
    space.replaceChildren(...calendar.spaces.map((s) => new Option(s.name, s.household === null ? "" : String(s.household))));
    space.value = chosen !== "" && calendar.spaces.some((s) => String(s.household) === chosen) ? chosen : spaceValue(calendar.default_space);
  }
  // Where an entry lives cannot be changed once it is made.
  space.disabled = editing !== null;
}

const spaceValue = (id: number | null) => (id === null ? "" : String(id));

function stopEditing() {
  editing = null;
  const space = byId<HTMLSelectElement>("cal-space");
  const keepSpace = space.value;
  byId<HTMLFormElement>("cal-form").reset();
  space.value = keepSpace;
  byId("cal-form-heading").textContent = text("calendar-add-heading");
  byId("cal-submit").textContent = text("calendar-add");
  byId<HTMLSelectElement>("cal-space").disabled = false;
}

export function drawCalendar(vm: ViewModel) {
  const calendar = vm.calendar;
  if (!calendar) return;
  if (byId("cal-month").textContent !== calendar.month_title) byId("cal-month").textContent = calendar.month_title;
  byId<HTMLButtonElement>("cal-go-today").disabled = calendar.on_today && calendar.selected?.day === todayOf(calendar);
  drawGrid(calendar);
  const detail = calendar.selected;
  byId("cal-detail").hidden = !detail;
  byId("cal-pick").hidden = !!detail;
  if (detail) {
    byId("cal-detail-title").textContent = detail.title;
    byId("cal-detail-list").dataset.actions = "true";
    drawEntries(byId("cal-detail-list"), detail.entries, false);
    byId("cal-detail-empty").hidden = detail.entries.length > 0;
  }
  drawEntries(byId("cal-today-list"), calendar.today, false);
  drawEntries(byId("cal-tomorrow-list"), calendar.tomorrow, false);
  byId("cal-today-empty").hidden = calendar.today.length > 0;
  byId("cal-tomorrow-empty").hidden = calendar.tomorrow.length > 0;
  // An entry that is gone ends its editing.
  if (editing !== null && ![detail?.entries ?? []].flat().some((row) => row.id === editing)) closeModal(byId<HTMLDialogElement>("cal-dialog"));
  selectedDay = detail?.day ?? selectedDay;
  drawForm(calendar);
  lastRows = detail?.entries ?? [];
}

const todayOf = (calendar: CalendarView) => calendar.cells.find((c) => c.today)?.day;

let lastRows: EntryRow[] = [];
// The day last looked at.
let selectedDay: string | null = null;

function arrow(): SVGSVGElement {
  const svg = document.createElementNS("http://www.w3.org/2000/svg", "svg");
  const path = document.createElementNS("http://www.w3.org/2000/svg", "path");
  path.setAttribute("d", icons.back);
  path.setAttribute("fill", "none");
  path.setAttribute("stroke", "currentColor");
  path.setAttribute("stroke-width", "2");
  svg.setAttribute("viewBox", "0 0 24 24");
  svg.setAttribute("aria-hidden", "true");
  svg.append(path);
  return svg;
}

export function openEntryAdd() {
  stopEditing();
  // A new entry starts on the day just looked at.
  if (selectedDay) byId<HTMLInputElement>("cal-day").value = selectedDay;
  openModal(byId<HTMLDialogElement>("cal-dialog"));
}

export function setUpCalendar(send: (event: Event) => void) {
  const dialog = byId<HTMLDialogElement>("cal-dialog");
  setUpModal(dialog, stopEditing);
  byId("cal-prev").append(arrow());
  const next = arrow();
  next.style.transform = "scaleX(-1)";
  byId("cal-next").append(next);
  byId("cal-prev").addEventListener("click", () => send({ type: "calendar_month", delta: -1 }));
  byId("cal-next").addEventListener("click", () => send({ type: "calendar_month", delta: 1 }));
  byId("cal-go-today").addEventListener("click", () => send({ type: "calendar_today" }));
  byId("cal-weeks").addEventListener("click", (event) => {
    const button = (event.target as Element).closest<HTMLElement>("[data-day]");
    if (!button) return;
    send({ type: "select_day", day: button.dataset.day! });
    selectedDay = button.dataset.day!;
  });
  byId("cal-detail-list").addEventListener("click", (event) => {
    const button = (event.target as Element).closest<HTMLElement>("[data-entry]");
    if (!button) return;
    const id = button.dataset.entry!;
    if (button.dataset.act === "delete") {
      send({ type: "delete_entry", id });
      return;
    }
    const row = lastRows.find((r) => r.id === id);
    if (!row) return;
    editing = id;
    byId<HTMLInputElement>("cal-title").value = row.title;
    byId<HTMLSelectElement>("cal-color").value = row.color;
    byId<HTMLInputElement>("cal-day").value = row.day;
    byId("cal-form-heading").textContent = text("calendar-edit-heading");
    byId("cal-submit").textContent = text("calendar-save");
    byId<HTMLSelectElement>("cal-space").disabled = true;
    openModal(dialog);
  });
  byId<HTMLFormElement>("cal-form").addEventListener("submit", (event) => {
    event.preventDefault();
    const title = byId<HTMLInputElement>("cal-title").value;
    const color = byId<HTMLSelectElement>("cal-color").value;
    const day = byId<HTMLInputElement>("cal-day").value;
    if (editing !== null) {
      send({ type: "edit_entry", id: editing, title, color, day });
    } else {
      const space = byId<HTMLSelectElement>("cal-space").value;
      send({ type: "add_entry", household: space === "" ? null : Number(space), title, color, day });
    }
    // The core reports what is wrong with an entry it did not take; one it
    // did take shows at once, so the form can be emptied.
    if (title.trim() !== "" && day !== "") closeModal(dialog);
  });
}
