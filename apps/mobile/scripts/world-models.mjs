// Shrinks the world models that Tripo exported (the island, the houses' furniture, the dungeon gates and the
// boost items of docs/design/3D-ASSETS.md) for phones. Each raw GLB is named after its key in
// assets/world/prompts.json:
//
//   node scripts/world-models.mjs <folder with raw GLBs>
//
// Per model: Tripo's meshopt compression is decoded (so three.js needs no decoder) and the texture is resized
// to 512 px (256 px for small things) and stored as JPEG. The result goes to assets/world/export/<key>.glb, and
// src/world/modelFiles.ts lists every key that has one.
// Needs `npx` to reach @gltf-transform/cli; it is not a dependency of the app.

import { execFileSync } from 'node:child_process';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const root = path.join(path.dirname(fileURLToPath(import.meta.url)), '..');
const out = path.join(root, 'assets', 'world', 'export');
const prompts = JSON.parse(fs.readFileSync(path.join(root, 'assets', 'world', 'prompts.json'), 'utf8'));
/** Small things are seen small: a quarter of the texture is plenty. */
const SMALL = new Set(['flower', 'mushroom', 'shell', 'conch', 'sand_dollar', 'coral', 'reed', 'rock', 'dig_spot', 'boost']);

const from = process.argv[2];
if (!from) {
  console.error('usage: node scripts/world-models.mjs <folder with raw GLBs>');
  process.exit(1);
}

const gltf = (...args) => execFileSync('npx', ['--yes', '@gltf-transform/cli@4', ...args], { stdio: 'inherit' });
fs.mkdirSync(out, { recursive: true });
const scratch = fs.mkdtempSync(path.join(os.tmpdir(), 'world-'));

for (const file of fs.readdirSync(from).filter((f) => f.endsWith('.glb'))) {
  const key = path.basename(file, '.glb');
  const asset = prompts.assets[key];
  if (!asset) {
    console.error(`skipped ${file}: not an asset in prompts.json`);
    continue;
  }
  const size = SMALL.has(key) || SMALL.has(asset.group) ? '256' : '512';
  const resized = path.join(scratch, file);
  gltf('resize', path.join(from, file), resized, '--width', size, '--height', size);
  gltf('jpeg', resized, path.join(out, file), '--quality', '82');
}

// The list Metro bundles: every asset that has a model, in the order of prompts.json.
const list = path.join(root, 'src', 'world', 'modelFiles.ts');
const have = Object.keys(prompts.assets).filter((k) => fs.existsSync(path.join(out, `${k}.glb`)));
const lines = have.map((k) => `  ${k}: require('../../assets/world/export/${k}.glb'),`);
const source = fs.readFileSync(list, 'utf8');
const start = source.indexOf('  // MODELS:');
const end = source.indexOf('  // END MODELS');
fs.writeFileSync(list, source.slice(0, source.indexOf('\n', start) + 1) + lines.map((l) => l + '\n').join('') + source.slice(end));
console.log(`${have.length} of ${Object.keys(prompts.assets).length} world assets have a model`);
