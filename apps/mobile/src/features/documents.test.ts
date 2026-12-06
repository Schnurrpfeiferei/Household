import { describe, expect, it } from 'vitest';

import { personal } from '../offline/collection';
import { checkFile, countIn, formatSize, groups, tidyName, typeAllowed, uploadPath, type DocumentsResponse } from './documents';

const limits = { max_bytes: 100, types: ['application/pdf', 'image/*'] };

describe('document rules', () => {
  it('refuses what the server refuses', () => {
    expect(checkFile({ name: 'a.pdf', size: 10, type: 'application/pdf' }, limits)).toBeNull();
    expect(checkFile({ name: 'a.png', size: 10, type: 'image/png' }, limits)).toBeNull();
    expect(checkFile({ name: 'a.pdf', size: 101, type: 'application/pdf' }, limits)).toBe('too-large');
    expect(checkFile({ name: 'a.html', size: 10, type: 'text/html' }, limits)).toBe('type');
    expect(checkFile({ name: 'a', size: 10, type: '' }, limits)).toBe('type');
    expect(checkFile({ name: ' ', size: 10, type: 'application/pdf' }, limits)).toBe('name');
    expect(checkFile({ name: 'a', size: 0, type: 'application/pdf' }, limits)).toBe('empty');
    expect(typeAllowed('image/', limits.types)).toBe(false);
    expect(typeAllowed('IMAGE/WEBP; x=1', limits.types)).toBe(true);
    expect(tidyName('  ../x ')).toBe('../x');
    expect(tidyName('a\nb')).toBeNull();
  });

  it('writes sizes for people and puts the space in the upload address', () => {
    expect(formatSize(300)).toBe('300 B');
    expect(formatSize(12 * 1024)).toBe('12 KB');
    expect(formatSize(1.5 * 1024 * 1024)).toBe('1.5 MB');
    expect(uploadPath('a b&c', { kind: 'household', id: 3 }, 7)).toBe('/api/documents?name=a+b%26c&household=3&folder=7');
    expect(uploadPath('x', personal, null)).toBe('/api/documents?name=x');
  });
});

describe('document groups', () => {
  const doc = (id: number, name: string, folder: number | null, created_ms: number, space = personal) => ({
    id, space, folder, name, content_type: 'application/pdf', size: 1, created_ms, can_change: true,
  });
  const data: DocumentsResponse = {
    ...limits,
    folders: [
      { id: 2, space: personal, name: 'Zoo', color: 'home', can_change: true },
      { id: 1, space: personal, name: 'Bank', color: 'money', can_change: true },
      { id: 3, space: { kind: 'household', id: 9 }, name: 'Other', color: 'home', can_change: true },
    ],
    documents: [doc(1, 'Lease', null, 1), doc(2, 'Statement', 1, 5), doc(3, 'Old statement', 1, 2), doc(4, 'Theirs', null, 9, { kind: 'household', id: 9 })],
  };

  it('lists loose documents first, then folders by name, newest first, of one space', () => {
    const g = groups(data, personal, '');
    expect(g.map((x) => x.folder?.name ?? null)).toEqual([null, 'Bank', 'Zoo']);
    expect(g[1].documents.map((d) => d.name)).toEqual(['Statement', 'Old statement']);
  });

  it('searches by name and drops groups without a match', () => {
    expect(groups(data, personal, 'LEASE').map((x) => x.folder)).toEqual([null]);
    expect(groups(data, personal, 'old').map((x) => x.folder?.name)).toEqual(['Bank']);
  });

  it('counts what deleting a folder deletes', () => {
    expect(countIn(data, 1)).toBe(2);
    expect(countIn(data, 2)).toBe(0);
  });
});
