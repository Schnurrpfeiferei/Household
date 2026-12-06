import { describe, expect, it } from 'vitest';

import { personal } from '../offline/collection';
import { Calendar } from './calendar';
import { Contacts, callLink, emailLink, isEmail, isPhone } from './contacts';
import { Notes } from './notes';

describe('contacts', () => {
  it('accepts phone numbers as people write them, and addresses with a dot in the domain', () => {
    expect(isPhone('+49 (30) 123-456')).toBe(true);
    expect(isPhone('12+3')).toBe(false);
    expect(isPhone('call me')).toBe(false);
    expect(isEmail('a@b.org')).toBe(true);
    expect(isEmail('a@b')).toBe(false);
    expect(isEmail('a b@c.org')).toBe(false);
  });

  it('refuses what the server would refuse, and queues nothing', () => {
    const c = new Contacts();
    expect(c.add(personal, { name: '' }, 'a')).toBe('name');
    expect(c.add(personal, { name: 'x', phone: 'abc' }, 'a')).toBe('phone');
    expect(c.add(personal, { name: 'x', email: 'nope' }, 'a')).toBe('email');
    expect(c.queued).toBe(0);
  });

  it('finds a phone number by its digits however it is written', () => {
    const c = new Contacts();
    c.add(personal, { name: 'Plumber', phone: '+49 30 123-456' }, 'a');
    c.add(personal, { name: 'Baker', phone: '555' }, 'b');
    expect(c.rows(personal, '30123', true).rows.map((r) => r.contact.name)).toEqual(['Plumber']);
    expect(c.rows(personal, 'BAK', true).rows.map((r) => r.contact.name)).toEqual(['Baker']);
  });

  it('makes links that cannot be broken by what was typed', () => {
    expect(callLink('+49 (30) 123-456')).toBe('tel:+4930123456');
    expect(emailLink('a&b@c.org')).toBe('mailto:a%26b@c.org');
  });
});

describe('notes', () => {
  it('needs a title or a text, and shows the first line when there is no title', () => {
    const n = new Notes();
    expect(n.add(personal, { title: ' ', text: '  ' }, 'a', 1)).toBe('empty');
    n.add(personal, { text: 'Milk\nand eggs' }, 'b', 1);
    expect(n.rows(personal, '', true)[0]).toMatchObject({ heading: 'Milk', snippet: 'and eggs', title: null });
  });

  it('lists the newest first, and searches title and text', () => {
    const n = new Notes();
    n.add(personal, { title: 'Old', text: 'x' }, 'a', 1);
    n.add(personal, { title: 'New', text: 'garden plan' }, 'b', 2);
    expect(n.rows(personal, '', true).map((r) => r.heading)).toEqual(['New', 'Old']);
    expect(n.rows(personal, 'GARDEN', true).map((r) => r.heading)).toEqual(['New']);
  });
});

describe('calendar', () => {
  it('checks title, colour and day', () => {
    const c = new Calendar();
    expect(c.add(personal, { title: '', color: 'home', day: '2026-03-10' }, 'a')).toBe('title');
    expect(c.add(personal, { title: 'x', color: 'pink', day: '2026-03-10' }, 'a')).toBe('color');
    expect(c.add(personal, { title: 'x', color: 'home', day: '2026-02-30' }, 'a')).toBe('day');
    expect(c.queued).toBe(0);
  });

  it('draws whole weeks starting on Monday, with markers for the entries of a day', () => {
    const c = new Calendar();
    // March 2026 starts on a Sunday, so the grid starts on Monday 23 February.
    for (const [i, color] of ['home', 'money', 'cooking', 'recipes'].entries()) {
      c.add(personal, { title: `e${i}`, color, day: '2026-03-10' }, `k${i}`);
    }
    const cells = c.month('2026-03-01', '2026-03-10');
    expect(cells).toHaveLength(42);
    expect(cells[0]).toMatchObject({ day: '2026-02-23', inMonth: false });
    const day = cells.find((cell) => cell.day === '2026-03-10')!;
    expect(day).toMatchObject({ today: true, count: 4, more: 1 });
    expect(day.markers).toHaveLength(3);
  });
});
