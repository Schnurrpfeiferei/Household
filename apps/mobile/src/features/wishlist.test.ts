import { describe, expect, it } from 'vitest';

import { personal } from '../offline/collection';
import { People, Wishes, isWebLink, tidy } from './wishlist';

const house = { kind: 'household', id: 3 } as const;
const plain = { got: false };

function setup() {
  const people = new People();
  return { people, wishes: new Wishes(people) };
}

describe('wishlist rules', () => {
  it('accepts only http and https links', () => {
    expect(isWebLink('https://example.org/a?b#c')).toBe(true);
    expect(isWebLink('HTTP://example.org')).toBe(true);
    for (const bad of ['ftp://example.org', 'javascript:alert(1)', 'example.org', 'https://', 'https://a b']) {
      expect(isWebLink(bad), bad).toBe(false);
    }
  });

  it('tidies text and refuses what the server refuses, queueing nothing', () => {
    const { wishes } = setup();
    expect(tidy({ title: '  Book ', note: '   ', got: false })).toEqual({
      fields: { title: 'Book', note: null, link: null, got: false, person: null, personKey: null },
    });
    expect(wishes.add(personal, { title: ' ', ...plain }, null, 'a')).toBe('title');
    expect(wishes.add(personal, { title: 'x', link: 'ftp://a.b', ...plain }, null, 'a')).toBe('link');
    expect(wishes.queued).toBe(0);
  });

  it('refuses a person of another space', () => {
    const { people, wishes } = setup();
    people.add(house, 'Mum', 'p1');
    const mum = people.entries()[0];
    const id = `l${'p1'}`;
    expect(wishes.add(personal, { title: 'Scarf', ...plain }, id, 'w1')).toBe('person');
    expect(wishes.add(house, { title: 'Scarf', ...plain }, id, 'w1')).toBeNull();
    expect(mum.data.space).toEqual(house);
  });
});

describe('wishlist order and search', () => {
  it('lists wishes without a person first, then people by name, open before got', () => {
    const { people, wishes } = setup();
    people.add(personal, 'Zoe', 'pz');
    people.add(personal, 'Ann', 'pa');
    wishes.add(personal, { title: 'Hat', ...plain }, 'lpz', 'w1');
    wishes.add(personal, { title: 'Book', got: true }, 'lpa', 'w2');
    wishes.add(personal, { title: 'Axe', ...plain }, 'lpa', 'w3');
    wishes.add(personal, { title: 'Loose', ...plain }, null, 'w4');
    const sections = wishes.sections(personal, '', false);
    expect(sections.map((s) => s.name)).toEqual([null, 'Ann', 'Zoe']);
    expect(sections[1].wishes.map((w) => w.title)).toEqual(['Axe', 'Book']);
  });

  it('finds a wish by title, note or link and drops sections without a match', () => {
    const { people, wishes } = setup();
    people.add(personal, 'Ann', 'pa');
    people.add(personal, 'Bob', 'pb');
    wishes.add(personal, { title: 'Lamp', link: 'https://shop.example/lamp', ...plain }, 'lpa', 'w1');
    wishes.add(personal, { title: 'Pen', note: 'blue ink', ...plain }, 'lpb', 'w2');
    expect(wishes.sections(personal, 'shop lamp', false).map((s) => s.name)).toEqual(['Ann']);
    expect(wishes.sections(personal, 'BLUE', false).map((s) => s.name)).toEqual(['Bob']);
  });

  it('moves a wish between people and counts what deleting a person deletes', () => {
    const { people, wishes } = setup();
    people.add(personal, 'Ann', 'pa');
    people.add(personal, 'Bob', 'pb');
    wishes.add(personal, { title: 'Lamp', ...plain }, 'lpa', 'w1');
    wishes.add(personal, { title: 'Pen', ...plain }, 'lpa', 'w2');
    expect(wishes.countFor('lpa')).toBe(2);
    const lamp = wishes.sections(personal, '', false)[0].wishes.find((w) => w.title === 'Lamp')!;
    const target = wishes.target(lamp.id)!;
    expect(wishes.edit(target, personal, { title: 'Lamp', ...plain }, 'lpb')).toBeNull();
    expect(wishes.countFor('lpa')).toBe(1);
    people.remove(people.target('lpa')!);
    expect(wishes.sections(personal, '', false).map((s) => s.name)).toEqual(['Bob']);
    expect(wishes.sections(personal, '', false)[0].wishes.map((w) => w.title)).toEqual(['Lamp']);
  });
});

describe('wishlist offline', () => {
  it('sends a person before the wishes for them, with the id the server gave', () => {
    const { people, wishes } = setup();
    people.add(personal, 'Ann', 'pa');
    wishes.add(personal, { title: 'Lamp', ...plain }, 'lpa', 'w1');
    // The wish waits for its person.
    expect(wishes.next()).toBeNull();
    const first = people.next()!;
    expect(people.request(first).path).toBe('/api/people');
    people.sent({ id: 7, space: personal, name: 'Ann', version: 1 });
    const next = wishes.next()!;
    expect(wishes.request(next).body).toMatchObject({ title: 'Lamp', person: 7 });
    expect(JSON.stringify(wishes.request(next).body)).not.toContain('personKey');
    wishes.sent({ id: 1, space: personal, title: 'Lamp', got: false, person: 7, version: 1 });
    expect(wishes.sections(personal, '', false)[0].name).toBe('Ann');
  });

  it('drops a wish whose person was refused for good', () => {
    const { people, wishes } = setup();
    people.add(personal, 'Ann', 'pa');
    wishes.add(personal, { title: 'Lamp', ...plain }, 'lpa', 'w1');
    people.refused();
    expect(wishes.next()).toBeNull();
    expect(wishes.queued).toBe(0);
  });
});
