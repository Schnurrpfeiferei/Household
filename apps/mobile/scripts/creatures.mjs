// Shrinks the creature models that Tripo exported (#306) for phones and lists them in
// src/creatures3d/models.ts. Each raw GLB is named after its species key:
//
//   node scripts/creatures.mjs <folder with raw GLBs>
//
// Per model: Tripo's meshopt compression is decoded (so three.js needs no decoder), the texture is
// resized to 512 px and stored as JPEG, and the keyframes of rigged models' clips (idle, walk, jump)
// are thinned where they change linearly. The result goes to assets/creatures/export/<species>.glb.
// Needs `npx` to reach @gltf-transform/cli; it is not a dependency of the app.

import { execFileSync } from 'node:child_process';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const root = path.join(path.dirname(fileURLToPath(import.meta.url)), '..');
const out = path.join(root, 'assets', 'creatures', 'export');
const list = path.join(root, 'src', 'creatures3d', 'models.ts');
const prompts = JSON.parse(fs.readFileSync(path.join(root, 'assets', 'creatures', 'prompts.json'), 'utf8'));

const from = process.argv[2];
if (!from) {
  console.error('usage: node scripts/creatures.mjs <folder with raw GLBs>');
  process.exit(1);
}

const gltf = (...args) => execFileSync('npx', ['--yes', '@gltf-transform/cli@4', ...args], { stdio: 'inherit' });
fs.mkdirSync(out, { recursive: true });
const scratch = fs.mkdtempSync(path.join(os.tmpdir(), 'creatures-'));

for (const file of fs.readdirSync(from).filter((f) => f.endsWith('.glb'))) {
  const species = path.basename(file, '.glb');
  if (!prompts.species[species]) {
    console.error(`skipped ${file}: not a species in prompts.json`);
    continue;
  }
  const resized = path.join(scratch, file);
  const resampled = path.join(scratch, `resampled-${file}`);
  gltf('resize', path.join(from, file), resized, '--width', '512', '--height', '512');
  gltf('resample', resized, resampled);
  gltf('jpeg', resampled, path.join(out, file), '--quality', '82');
}

// The list Metro bundles: every species that has a model, in the catalog's order.
const have = Object.keys(prompts.species).filter((s) => fs.existsSync(path.join(out, `${s}.glb`)));
const lines = have.map((s) => `  ${s}: require('../../assets/creatures/export/${s}.glb'),`);
const source = fs.readFileSync(list, 'utf8');
const start = source.indexOf('  // MODELS:');
const end = source.indexOf('  // END MODELS');
const head = source.slice(0, source.indexOf('\n', start) + 1);
fs.writeFileSync(list, head + lines.map((l) => l + '\n').join('') + source.slice(end));
console.log(`${have.length} of ${Object.keys(prompts.species).length} species have a model`);
