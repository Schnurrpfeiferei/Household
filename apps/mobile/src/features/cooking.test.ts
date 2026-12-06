import { describe, expect, it } from 'vitest';

import { clock, cookSteps, finished, findTimes, highlight, remaining, startTimer } from './cooking';

const secs = (text: string) => findTimes(text).map((t) => t.seconds);

describe('times in a step', () => {
  it('finds 30 minutes', () => expect(secs('Bake 30 minutes until golden.')).toEqual([1800]));
  it('adds 1 hour 30 minutes into one timer of 90 minutes', () => {
    expect(secs('Simmer for 1 hour 30 minutes.')).toEqual([5400]);
    expect(secs('Simmer for 1 hour and 30 minutes.')).toEqual([5400]);
  });
  it('keeps two separate times apart', () => expect(secs('Fry 5 minutes, turn, then fry for 3 minutes more')).toEqual([300, 180]));
  it('reads all five languages', () => {
    expect(secs('30 Minuten backen')).toEqual([1800]);
    expect(secs('Hornear 45 minutos')).toEqual([2700]);
    expect(secs('Cuire 20 minutes')).toEqual([1200]);
    expect(secs('Cuocere 15 minuti')).toEqual([900]);
    expect(secs('1 Stunde 15 Minuten')).toEqual([4500]);
    expect(secs('1 heure 30 minutes')).toEqual([5400]);
    expect(secs('2 ore')).toEqual([7200]);
    expect(secs('1 hora y 10 minutos')).toEqual([4200]);
  });
  it('reads decimals, fractions and seconds', () => {
    expect(secs('1.5 hours')).toEqual([5400]);
    expect(secs('1,5 Stunden')).toEqual([5400]);
    expect(secs('½ hour')).toEqual([1800]);
    expect(secs('1/2 hour')).toEqual([1800]);
    expect(secs('45 sec')).toEqual([45]);
  });
  it('takes the lower end of a range', () => expect(secs('Bake 20-25 minutes')).toEqual([1200]));
  it('ignores words that are no time', () => {
    expect(secs('Add 2 cups of flour')).toEqual([]);
    expect(secs('Use 3 eggs')).toEqual([]);
    expect(secs('Bake at 180 degrees')).toEqual([]);
  });
});

describe('highlighting', () => {
  it('marks times, amounts and ingredient names', () => {
    const p = highlight('Mix 200 g flour and the eggs, bake 30 minutes.', ['flour', 'eggs']);
    expect(p.map((x) => [x.text, x.kind])).toEqual([
      ['Mix ', 'plain'],
      ['200 g', 'amount'],
      [' ', 'plain'],
      ['flour', 'ingredient'],
      [' and the ', 'plain'],
      ['eggs', 'ingredient'],
      [', bake ', 'plain'],
      ['30 minutes', 'time'],
      ['.', 'plain'],
    ]);
    expect(p.find((x) => x.kind === 'time')?.seconds).toBe(1800);
  });
  it('gives the text back unchanged', () => {
    const text = 'Stir 2 tbsp sugar into the milk for 1 hour 30 minutes';
    expect(highlight(text, ['sugar', 'milk']).map((x) => x.text).join('')).toBe(text);
  });
  it('does not mark part of a word', () => expect(highlight('Add buttermilk', ['butter']).every((x) => x.kind === 'plain')).toBe(true));
  it('survives names with special characters', () => expect(() => highlight('x', ['a(b', '[c'])).not.toThrow());
});

describe('steps', () => {
  it('numbers steps across sections', () => {
    const s = cookSteps({ step_groups: [{ name: 'Dough', steps: ['a', 'b'] }, { name: null, steps: ['c'] }] } as never);
    expect(s.map((x) => [x.section, x.number])).toEqual([['Dough', 1], ['Dough', 2], [null, 3]]);
  });
});

describe('timers', () => {
  it('count down from the end moment, whatever happened in between', () => {
    const t = startTimer('a', 'Bake', 1800, 1_000_000);
    expect(remaining(t, 1_000_000)).toBe(1800);
    expect(remaining(t, 1_000_000 + 600_000)).toBe(1200);
    // back from the background after 40 minutes
    expect(remaining(t, 1_000_000 + 2_400_000)).toBe(0);
    expect(finished(t, 1_000_000 + 2_400_000)).toBe(true);
    expect(finished(t, 1_000_000 + 1_799_000)).toBe(false);
  });
  it('shows a clock', () => {
    expect(clock(5400)).toBe('1:30:00');
    expect(clock(45)).toBe('0:45');
    expect(clock(1800)).toBe('30:00');
  });
});
