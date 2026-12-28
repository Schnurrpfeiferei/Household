import { describe, expect, it } from 'vitest';

import { buildDay, inPart, moveTo, partOfHour, type DayInput } from './timeline';

const empty = (): DayInput => ({ tasks: [], routines: [], meals: [], bills: [], events: [] });
const DAY = '2026-12-10';

describe('buildDay', () => {
  it('puts a task, a meal, a bill and an event on one line in time order', () => {
    const input = empty();
    input.tasks.push({ row: 't1', title: 'Bins', due: DAY, done: false, household: null, waiting: false });
    input.meals.push({ row: 'm1', title: 'Dal', day: DAY, slot: 'midday', recipe: 'r1', servings: 2, household: 3, waiting: false });
    input.meals.push({ row: 'm0', title: 'Porridge', day: DAY, slot: 'breakfast', recipe: 'r0', servings: 1, household: null, waiting: false });
    input.bills.push({ row: 'b1', name: 'Rent', due: DAY, amount: 85000, household: 3, waiting: false });
    input.events.push({ row: 'e1', title: 'Football', day: DAY, household: null, waiting: false });
    const items = buildDay(input, DAY, DAY, { 'event:e1': 'evening' });
    expect(items.map((i) => i.key)).toEqual(['meal:m0', 'task:t1', 'bill:b1', 'meal:m1', 'event:e1']);
    expect(items.map((i) => i.part)).toEqual(['morning', 'morning', 'morning', 'afternoon', 'evening']);
  });

  it('brings earlier open tasks and bills to today as late, but not to other days', () => {
    const input = empty();
    input.tasks.push({ row: 't1', title: 'Old', due: '2026-12-01', done: false, household: null, waiting: false });
    input.bills.push({ row: 'b1', name: 'Water', due: '2026-12-05', amount: 100, household: null, waiting: false });
    const today = buildDay(input, DAY, DAY, {});
    expect(today.map((i) => [i.key, i.late])).toEqual([
      ['task:t1', true],
      ['bill:b1', true],
    ]);
    expect(buildDay(input, '2026-12-11', DAY, {})).toEqual([]);
  });

  it('keeps a task ticked today on the line, and hides older done tasks', () => {
    const input = empty();
    input.tasks.push({ row: 't1', title: 'Ticked now', due: DAY, done: true, household: null, waiting: false });
    input.tasks.push({ row: 't2', title: 'Done before', due: DAY, done: true, household: null, waiting: false });
    const items = buildDay(input, DAY, DAY, {}, new Set(['task:t1']));
    expect(items.map((i) => [i.key, i.done])).toEqual([['task:t1', true]]);
  });

  it('shows due recurring tasks on today and on their day ahead', () => {
    const input = empty();
    input.routines.push({ row: 'r1', title: 'Water plants', due: '2026-12-08', lateDays: 2, household: null, waiting: false });
    input.routines.push({ row: 'r2', title: 'Feed fish', due: '2026-12-12', lateDays: 0, household: null, waiting: false });
    expect(buildDay(input, DAY, DAY, {}).map((i) => [i.key, i.late])).toEqual([['routine:r1', true]]);
    expect(buildDay(input, '2026-12-12', DAY, {}).map((i) => i.key)).toEqual(['routine:r2']);
  });

  it('splits by part and moves items', () => {
    const input = empty();
    input.tasks.push({ row: 't1', title: 'A', due: DAY, done: false, household: null, waiting: false });
    const placed = moveTo({}, 'task:t1', 'evening');
    const items = buildDay(input, DAY, DAY, placed);
    expect(inPart(items, 'morning')).toEqual([]);
    expect(inPart(items, 'evening').map((i) => i.key)).toEqual(['task:t1']);
  });

  it('names the part of an hour', () => {
    expect([8, 12, 16, 17, 23].map(partOfHour)).toEqual(['morning', 'afternoon', 'afternoon', 'evening', 'evening']);
  });
});

describe('the household focus', () => {
  it('shows open household tasks without a day on today, and no personal ones', () => {
    const input: DayInput = { ...empty(), undatedHousehold: true };
    input.tasks.push({ row: 'h', title: 'Bins', due: null, done: false, household: 3, waiting: false });
    input.tasks.push({ row: 'p', title: 'Diary', due: null, done: false, household: null, waiting: false });
    input.tasks.push({ row: 'd', title: 'Done', due: null, done: true, household: 3, waiting: false });
    expect(buildDay(input, DAY, DAY, {}).map((i) => i.key)).toEqual(['task:h']);
    expect(buildDay(input, '2026-12-11', DAY, {})).toEqual([]);
    expect(buildDay({ ...input, undatedHousehold: false }, DAY, DAY, {})).toEqual([]);
  });
});
