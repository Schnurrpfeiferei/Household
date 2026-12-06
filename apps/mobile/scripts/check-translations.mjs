// Fails when a language is missing a text, has an extra one, or uses other
// placeholders than English. English is the reference catalog.

import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const dir = path.join(path.dirname(fileURLToPath(import.meta.url)), '..', 'src', 'i18n', 'locales');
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

if (problems.length) {
  console.error(problems.join('\n'));
  process.exit(1);
}
console.log('translations ok');
