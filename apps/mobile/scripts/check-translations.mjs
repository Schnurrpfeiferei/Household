// Fails when a language is missing a text, has an extra one, or uses other
// placeholders than English, and when the code asks for a text that English
// does not have. English is the reference catalog.

import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const root = path.join(path.dirname(fileURLToPath(import.meta.url)), '..');
const dir = path.join(root, 'src', 'i18n', 'locales');
const load = (code) => JSON.parse(fs.readFileSync(path.join(dir, `${code}.json`), 'utf8'));
const placeholders = (text) => [...text.matchAll(/\{\{(\w+)\}\}/g)].map((m) => m[1]).sort().join(',');

const reference = load('en');
const problems = [];

for (const code of ['de', 'es', 'fr', 'it']) {
  const catalog = load(code);
  for (const [key, text] of Object.entries(reference)) {
    if (!(key in catalog)) problems.push(`${code}: missing "${key}"`);
    else if (placeholders(catalog[key]) !== placeholders(text)) {
      problems.push(`${code}: "${key}" has other placeholders than English`);
    }
  }
  for (const key of Object.keys(catalog)) {
    if (!(key in reference)) problems.push(`${code}: "${key}" is not in English`);
  }
}

// Every text the code asks for must exist. Plural texts are asked for by their
// base name; texts built from a prefix need at least one text with it.
const sources = [path.join(root, 'App.tsx')];
const walk = (d) => {
  for (const entry of fs.readdirSync(d, { withFileTypes: true })) {
    const p = path.join(d, entry.name);
    if (entry.isDirectory()) {
      if (entry.name !== 'locales') walk(p);
    } else if (/\.tsx?$/.test(entry.name) && !/\.test\./.test(entry.name)) sources.push(p);
  }
};
walk(path.join(root, 'src'));

const keys = Object.keys(reference);
const known = (key) => keys.some((k) => k === key || k.replace(/_(zero|one|other)$/, '') === key);
const literal = /\bt\(\s*'([a-z0-9-]+)'/g;
const prefixed = /\bt\(\s*`([a-z0-9-]+-)\$\{/g;

for (const file of sources) {
  const text = fs.readFileSync(file, 'utf8');
  for (const m of text.matchAll(literal)) {
    if (!known(m[1])) problems.push(`${path.basename(file)}: unknown text "${m[1]}"`);
  }
  for (const m of text.matchAll(prefixed)) {
    if (!keys.some((k) => k.startsWith(m[1]))) {
      problems.push(`${path.basename(file)}: no texts start with "${m[1]}"`);
    }
  }
}

if (problems.length) {
  console.error(problems.join('\n'));
  process.exit(1);
}
console.log('translations ok');
