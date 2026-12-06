// To-do tasks and recurring routines.
// Port of apps/server/src/protocol/task.rs and crates/core/src/tasks.rs.

import {
  Collection,
  rowId,
  sameSpace,
  type Creation,
  type Definition,
  type Entity,
  type Entry,
  type Space,
  type Target,
} from '../offline/collection';
import { chars, daysBetween, hasControl, isDay, plusDays, tidyText } from './text';

export const MAX_TITLE_CHARS = 200;
export const MAX_NOTE_CHARS = 2000;
export const MIN_REPEAT_DAYS = 1;
export const MAX_REPEAT_DAYS = 365;

export const repeatKinds = ['chore', 'maintenance', 'plant', 'pet'] as const;
export type RepeatKind = (typeof repeatKinds)[number];

export interface NewRepeat {
  kind: RepeatKind;
  every_days: number;
}

export interface Repeat extends NewRepeat {
  /** The day it was last checked. */
  checked?: string | null;
  /** The day it was checked before, which taking the check back returns to. */
  previous?: string | null;
}

export interface Task extends Entity {
  title: string;
  note?: string | null;
  due?: string | null;
  assignee?: number | null;
  done: boolean;
  repeat?: Repeat | null;
}

export interface CreateTask extends Creation {
  title: string;
  note?: string | null;
  due?: string | null;
  assignee?: number | null;
  repeat?: NewRepeat | null;
}

export interface UpdateTask {
  title: string;
  note?: string | null;
  repeat?: NewRepeat | null;
}

export type TaskOp =
  | { done: boolean }
  | { check: string | null }
  | { update: UpdateTask }
  | { delete: true };

export type Refusal = 'title' | 'note' | 'due' | 'assignee' | 'interval';

export interface Entered {
  title: string;
  note?: string | null;
  due?: string | null;
  assignee?: number | null;
  repeat?: NewRepeat | null;
}

const validRepeat = (r: NewRepeat) =>
  Number.isInteger(r.every_days) && r.every_days >= MIN_REPEAT_DAYS && r.every_days <= MAX_REPEAT_DAYS;

type Texts = { refusal: Refusal } | { refusal?: undefined; title: string; note: string | null };

function tidyTexts(title: string, note: string | null | undefined): Texts {
  const t = title.trim();
  if (chars(t) < 1 || chars(t) > MAX_TITLE_CHARS || hasControl(t)) return { refusal: 'title' };
  const n = tidyText(note);
  if (n !== null && chars(n) > MAX_NOTE_CHARS) return { refusal: 'note' };
  return { title: t, note: n };
}

const definition: Definition<Task, CreateTask, TaskOp> = {
  fromCreate: ({ key: _key, repeat, ...rest }) => ({
    ...rest,
    id: 0,
    version: 0,
    done: false,
    repeat: repeat ? { ...repeat, checked: null, previous: null } : null,
  }),
  apply(task, op) {
    if ('delete' in op) return null;
    if ('done' in op) return { ...task, done: op.done };
    if ('check' in op) {
      const repeat = task.repeat;
      if (!repeat) return task;
      if (op.check === null) {
        return { ...task, repeat: { ...repeat, checked: repeat.previous ?? null, previous: null } };
      }
      if (repeat.checked === op.check) return task;
      return { ...task, repeat: { ...repeat, previous: repeat.checked ?? null, checked: op.check } };
    }
    const { title, note, repeat } = op.update;
    return {
      ...task,
      title,
      note,
      repeat: repeat && task.repeat ? { ...task.repeat, kind: repeat.kind, every_days: repeat.every_days } : task.repeat,
    };
  },
  createRequest: (create) => ({ method: 'POST', path: '/api/tasks', body: create }),
  opRequest(op, id) {
    if ('delete' in op) return { method: 'DELETE', path: `/api/tasks/${id}` };
    if ('done' in op) return { method: 'PUT', path: `/api/tasks/${id}`, body: { done: op.done } };
    if ('check' in op) return { method: 'POST', path: `/api/tasks/${id}/check`, body: { day: op.check } };
    return { method: 'PUT', path: `/api/tasks/${id}/edit`, body: op.update };
  },
};

export interface TaskRow {
  id: string;
  task: Task;
  waiting: boolean;
  overdue: boolean;
}

export interface Routine {
  id: string;
  task: Task & { repeat: Repeat };
  waiting: boolean;
  /** The day it is due, or null if its last check is not a day. */
  due: string | null;
  dueNow: boolean;
  lateDays: number;
}

/** When a recurring task is due: `every_days` after it was last checked, or now. */
export function routineOf(entry: Entry<Task>, today: string): Routine | null {
  const repeat = entry.data.repeat;
  if (!repeat) return null;
  const due = repeat.checked ? (isDay(repeat.checked) ? plusDays(repeat.checked, repeat.every_days) : null) : today;
  const late = due ? Math.max(0, daysBetween(due, today)) : 0;
  return {
    id: rowId(entry.target),
    task: entry.data as Task & { repeat: Repeat },
    waiting: entry.waiting,
    due,
    dueNow: due === null || due <= today,
    lateDays: late,
  };
}

export class Tasks extends Collection<Task, CreateTask, TaskOp> {
  /** Narrows the routines to one kind, or all of them. */
  filter: RepeatKind | null = null;

  constructor() {
    super(definition);
  }

  /** Checks what was entered and queues a new task. `members` are the household's. */
  add(space: Space, entered: Entered, key: string, members: number[]): Refusal | null {
    const texts = tidyTexts(entered.title, entered.note);
    if (texts.refusal) return texts.refusal;
    const due = tidyText(entered.due);
    if (due !== null && !isDay(due)) return 'due';
    const assignee = entered.assignee ?? null;
    if (assignee !== null && (space.kind !== 'household' || !members.includes(assignee))) return 'assignee';
    const repeat = entered.repeat ?? null;
    if (repeat && (!validRepeat(repeat) || due !== null || assignee !== null)) return 'interval';
    this.create({ key, space, title: texts.title, note: texts.note, due, assignee, repeat });
    return null;
  }

  update(target: Target, title: string, note: string | null | undefined, repeat?: NewRepeat | null): Refusal | null {
    const texts = tidyTexts(title, note);
    if (texts.refusal) return texts.refusal;
    if (repeat && !validRepeat(repeat)) return 'interval';
    this.change(target, { update: { title: texts.title, note: texts.note, repeat: repeat ?? null } });
    return null;
  }

  setDone(target: Target, done: boolean): void {
    this.change(target, { done });
  }

  check(target: Target, day: string): void {
    this.change(target, { check: day });
  }

  uncheck(target: Target): void {
    this.change(target, { check: null });
  }

  remove(target: Target): void {
    this.change(target, { delete: true });
  }

  /** The tasks of `space`, open first, then by due day. */
  rows(space: Space, today: string): TaskRow[] {
    return this.entries()
      .filter((e) => !e.data.repeat && sameSpace(e.data.space, space))
      .sort((a, b) => compareTasks(a, b))
      .map((e) => toRow(e, today));
  }

  /** Open tasks of every space that are due today or earlier. */
  dueToday(today: string): TaskRow[] {
    return this.entries()
      .filter((e) => !e.data.repeat && !e.data.done && !!e.data.due && e.data.due <= today)
      .sort((a, b) => (a.data.due ?? '').localeCompare(b.data.due ?? '') || a.order - b.order)
      .map((e) => toRow(e, today));
  }

  /** Routines of `space`, due ones first, then by due day. With `space` null: every due one. */
  routines(space: Space | null, today: string): Routine[] {
    const all = this.entries()
      .map((e) => routineOf(e, today))
      .filter((r): r is Routine => r !== null);
    all.sort((a, b) => Number(!a.dueNow) - Number(!b.dueNow) || (a.due ?? '').localeCompare(b.due ?? ''));
    if (space === null) return all.filter((r) => r.dueNow);
    return all.filter(
      (r) => sameSpace(r.task.space, space) && (this.filter === null || this.filter === r.task.repeat.kind),
    );
  }
}

function compareTasks(a: Entry<Task>, b: Entry<Task>): number {
  const key = (e: Entry<Task>) => [Number(e.data.done), Number(!e.data.due), e.data.due ?? '', e.order] as const;
  const [x, y] = [key(a), key(b)];
  return x[0] - y[0] || x[1] - y[1] || x[2].localeCompare(y[2]) || x[3] - y[3];
}

function toRow(e: Entry<Task>, today: string): TaskRow {
  return {
    id: rowId(e.target),
    task: e.data,
    waiting: e.waiting,
    overdue: !e.data.done && !!e.data.due && e.data.due < today,
  };
}
