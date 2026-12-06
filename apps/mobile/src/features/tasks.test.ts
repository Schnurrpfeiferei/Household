import { describe, expect, it } from 'vitest';

import { personal } from '../offline/collection';
import { Tasks, type Task } from './tasks';

const TODAY = '2026-03-10';
const task = (id: number, title: string, extra: Partial<Task> = {}): Task => ({
  id,
  space: personal,
  title,
  done: false,
  version: 1,
  ...extra,
});
const routine = (id: number, every: number, checked: string | null): Task =>
  task(id, `R${id}`, { repeat: { kind: 'chore', every_days: every, checked, previous: null } });

describe('to-do tasks', () => {
  it('lists open tasks first, by due day, those without a day last', () => {
    const t = new Tasks();
    t.fetched({
      items: [
        task(1, 'no day'),
        task(2, 'later', { due: '2026-03-20' }),
        task(3, 'done', { done: true, due: '2026-03-01' }),
        task(4, 'sooner', { due: '2026-03-12' }),
      ],
      head: 4,
    });
    expect(t.rows(personal, TODAY).map((r) => r.task.title)).toEqual(['sooner', 'later', 'no day', 'done']);
  });

  it('marks open tasks before today as overdue, and lists them for today', () => {
    const t = new Tasks();
    t.fetched({ items: [task(1, 'late', { due: '2026-03-09' }), task(2, 'ok', { due: '2026-03-11' })], head: 2 });
    expect(t.rows(personal, TODAY).map((r) => [r.task.title, r.overdue])).toEqual([
      ['late', true],
      ['ok', false],
    ]);
    expect(t.dueToday(TODAY).map((r) => r.task.title)).toEqual(['late']);
  });

  it('shows a task as done at once', () => {
    const t = new Tasks();
    t.fetched({ items: [task(1, 'a')], head: 1 });
    t.setDone(t.target('s1')!, true);
    expect(t.rows(personal, TODAY)[0]).toMatchObject({ waiting: true, task: { done: true } });
  });

  it.each([
    [{ title: ' ' }, 'title'],
    [{ title: 'x', due: '2026-02-30' }, 'due'],
    [{ title: 'x', assignee: 5 }, 'assignee'],
    [{ title: 'x', repeat: { kind: 'plant' as const, every_days: 0 } }, 'interval'],
    [{ title: 'x', due: '2026-03-01', repeat: { kind: 'plant' as const, every_days: 3 } }, 'interval'],
  ])('refuses %j', (entered, refusal) => {
    const t = new Tasks();
    expect(t.add(personal, entered, 'k', [])).toBe(refusal);
    expect(t.queued).toBe(0);
  });
});

describe('routines', () => {
  it('is due again the set number of days after it was checked', () => {
    const t = new Tasks();
    t.fetched({ items: [routine(1, 7, '2026-03-01'), routine(2, 7, '2026-03-08')], head: 2 });
    const [late, later] = t.routines(personal, TODAY);
    expect(late).toMatchObject({ due: '2026-03-08', dueNow: true, lateDays: 2 });
    expect(later).toMatchObject({ due: '2026-03-15', dueNow: false, lateDays: 0 });
  });

  it('is due at once when it was never checked', () => {
    const t = new Tasks();
    t.fetched({ items: [routine(1, 7, null)], head: 1 });
    expect(t.routines(personal, TODAY)[0]).toMatchObject({ due: TODAY, dueNow: true, lateDays: 0 });
  });

  it('moves its due day when checked, and takes the check back', () => {
    const t = new Tasks();
    t.fetched({ items: [routine(1, 7, '2026-03-01')], head: 1 });
    const target = t.target('s1')!;
    t.check(target, TODAY);
    expect(t.routines(personal, TODAY)[0]).toMatchObject({ due: '2026-03-17', dueNow: false });
    t.uncheck(target);
    expect(t.routines(personal, TODAY)[0]).toMatchObject({ due: '2026-03-08', dueNow: true });
  });

  it('checking twice on the same day changes nothing more', () => {
    const t = new Tasks();
    t.fetched({ items: [routine(1, 7, '2026-03-01')], head: 1 });
    t.check(t.target('s1')!, TODAY);
    t.check(t.target('s1')!, TODAY);
    t.uncheck(t.target('s1')!);
    expect(t.routines(personal, TODAY)[0].task.repeat.checked).toBe('2026-03-01');
  });

  it('can be narrowed to one kind, and the due ones of every space are listed for today', () => {
    const t = new Tasks();
    t.fetched({
      items: [
        routine(1, 7, null),
        task(2, 'plant', { repeat: { kind: 'plant', every_days: 3, checked: '2026-03-10' } }),
      ],
      head: 2,
    });
    t.filter = 'plant';
    expect(t.routines(personal, TODAY).map((r) => r.task.title)).toEqual(['plant']);
    expect(t.routines(null, TODAY).map((r) => r.task.title)).toEqual(['R1']);
  });

  it('sends a check as a request for that day', () => {
    const t = new Tasks();
    t.fetched({ items: [routine(1, 7, null)], head: 1 });
    t.check(t.target('s1')!, TODAY);
    expect(t.request(t.next()!)).toEqual({ method: 'POST', path: '/api/tasks/1/check', body: { day: TODAY } });
  });
});
