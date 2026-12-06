// Documents kept on the server's disk. They need a connection, so there is no
// queue: every change is a request. Port of apps/server/src/protocol/document.rs.

import { chars, hasControl } from './text';
import type { Space } from '../offline/collection';

export const MAX_NAME_CHARS = 200;
export const COLORS = ['recipes', 'cooking', 'money', 'home'] as const;
export type FolderColor = (typeof COLORS)[number];

export interface Folder {
  id: number;
  space: Space;
  name: string;
  color: string;
  can_change: boolean;
}

export interface DocumentFile {
  id: number;
  space: Space;
  folder?: number | null;
  name: string;
  content_type: string;
  size: number;
  created_ms: number;
  can_change: boolean;
}

export interface DocumentsResponse {
  folders: Folder[];
  documents: DocumentFile[];
  max_bytes: number;
  types: string[];
}

const sameSpace = (a: Space, b: Space) =>
  a.kind === 'personal' ? b.kind === 'personal' : b.kind === 'household' && a.id === b.id;

/** The name trimmed, or null when it is empty, too long or has a control character. */
export function tidyName(name: string): string | null {
  const tidy = name.trim();
  return tidy && chars(tidy) <= MAX_NAME_CHARS && !hasControl(tidy) ? tidy : null;
}

/** Whether `type` is one of `allowed`; an entry like `image/*` allows a whole group. */
export function typeAllowed(type: string, allowed: string[]): boolean {
  const kind = type.split(';')[0].trim().toLowerCase();
  if (!kind) return false;
  return allowed.some((rule) => {
    const r = rule.trim().toLowerCase();
    return r.endsWith('/*') ? kind.startsWith(r.slice(0, -1)) && kind.length > r.length - 1 : r === kind;
  });
}

export type Refusal = 'name' | 'too-large' | 'type' | 'empty';

/** What the server would refuse about a file, found before it is sent. */
export function checkFile(
  file: { name: string; size: number; type: string },
  limits: { max_bytes: number; types: string[] },
): Refusal | null {
  if (!tidyName(file.name)) return 'name';
  if (file.size <= 0) return 'empty';
  if (file.size > limits.max_bytes) return 'too-large';
  if (!typeAllowed(file.type, limits.types)) return 'type';
  return null;
}

/** A size for people: 1.5 MB, 12 KB, 300 B. */
export function formatSize(bytes: number): string {
  if (bytes < 1024) return `${bytes} B`;
  if (bytes < 1024 * 1024) return `${Math.round(bytes / 1024)} KB`;
  return `${(bytes / (1024 * 1024)).toFixed(1)} MB`;
}

export interface Group {
  /** The folder, or null for documents in none. */
  folder: Folder | null;
  documents: DocumentFile[];
}

/**
 * The folders and documents of `space` that match `search` in their name:
 * documents without a folder first, then a group per folder by name. Newest
 * documents come first. While searching, groups without a match are left out.
 */
export function groups(data: DocumentsResponse, space: Space, search: string): Group[] {
  const needle = search.trim().toLowerCase();
  const mine = data.documents
    .filter((d) => sameSpace(d.space, space) && d.name.toLowerCase().includes(needle))
    .sort((a, b) => b.created_ms - a.created_ms || b.id - a.id);
  const result: Group[] = [];
  const loose = mine.filter((d) => d.folder == null);
  if (loose.length) result.push({ folder: null, documents: loose });
  const folders = data.folders
    .filter((f) => sameSpace(f.space, space))
    .sort((a, b) => a.name.toLowerCase().localeCompare(b.name.toLowerCase()) || a.id - b.id);
  for (const folder of folders) {
    const documents = mine.filter((d) => d.folder === folder.id);
    if (documents.length || needle === '') result.push({ folder, documents });
  }
  return result;
}

/** How many documents deleting `folder` deletes. */
export const countIn = (data: DocumentsResponse, folder: number): number =>
  data.documents.filter((d) => d.folder === folder).length;

export const uploadPath = (name: string, space: Space, folder: number | null): string => {
  const query = new URLSearchParams({ name });
  if (space.kind === 'household') query.set('household', String(space.id));
  if (folder !== null) query.set('folder', String(folder));
  return `/api/documents?${query.toString()}`;
};
