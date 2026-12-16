// Draws the pictures of the chests, from the GLB models in assets/chest/export:
// each chest at FRAMES points of its "Open" clip, from shut to wide open, so a
// phone (and the web) can show the lid at any point of the opening (ChestArt).
// Run it again after a chest model changes:
//
//   node scripts/render-chest-sprites.mjs
//
// It writes assets/chest/sprites/*.png and src/avatar3d/chests.generated.ts.
// Needs Chromium with WebGL (software rendering is fine) and playwright.

import { execFileSync } from 'node:child_process';
import fs from 'node:fs';
import http from 'node:http';
import os from 'node:os';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { createRequire } from 'node:module';

const { chromium } = createRequire(import.meta.url)('playwright');

const root = path.join(path.dirname(fileURLToPath(import.meta.url)), '..');
const chests = path.join(root, 'assets', 'chest');
const out = path.join(chests, 'sprites');
const FRAMES = 8;
// The kinds the server knows. The creature chest comes in wood, silver and gold by the colour of its rail.
const KINDS = {
  wooden: { file: 'chest_creature' },
  silver: { file: 'chest_creature', rail: '#b9c2cc' },
  golden: { file: 'chest_creature', rail: '#f2c14e' },
  clothing: { file: 'chest_cloth' },
  boost: { file: 'chest_utility' },
  // The weekly chest (#251): the creature chest with a royal purple rail.
  royal: { file: 'chest_creature', rail: '#8e5bd9' },
};

const work = fs.mkdtempSync(path.join(os.tmpdir(), 'chests-'));
execFileSync('bun', ['build', path.join(root, 'scripts', 'sprites', 'chest-page.ts'), '--outfile', path.join(work, 'page.js'), '--target', 'browser'], { stdio: 'inherit' });
fs.writeFileSync(path.join(work, 'index.html'), '<!doctype html><meta charset="utf-8"><body><script src="/page.js"></script></body>');
const server = http.createServer((req, res) => {
  const url = decodeURIComponent(req.url.split('?')[0]);
  const file = url.startsWith('/assets/chest/') ? path.join(chests, url.slice('/assets/chest/'.length)) : path.join(work, url === '/' ? 'index.html' : url);
  if (!file.startsWith(chests) && !file.startsWith(work)) return res.writeHead(403).end();
  fs.readFile(file, (error, data) => {
    if (error) return res.writeHead(404).end();
    res.writeHead(200, { 'content-type': { '.js': 'text/javascript', '.html': 'text/html', '.glb': 'model/gltf-binary' }[path.extname(file)] ?? 'application/octet-stream' }).end(data);
  });
});
await new Promise((resolve) => server.listen(0, '127.0.0.1', resolve));
const browser = await chromium.launch({ args: ['--use-angle=swiftshader', '--use-gl=angle', '--enable-unsafe-swiftshader', '--ignore-gpu-blocklist'] });
const page = await browser.newPage();
page.on('pageerror', (e) => console.error(e));
await page.goto(`http://127.0.0.1:${server.address().port}/`);

fs.rmSync(out, { recursive: true, force: true });
fs.mkdirSync(out, { recursive: true });
const lines = [];
for (const [kind, spec] of Object.entries(KINDS)) {
  const frames = [];
  for (let i = 0; i < FRAMES; i++) {
    const url = await page.evaluate((s) => window.chest(s), { ...spec, lid: i / (FRAMES - 1) });
    const name = `${kind}-${i}.png`;
    fs.writeFileSync(path.join(out, name), Buffer.from(url.split(',')[1], 'base64'));
    frames.push(`    require('../../assets/chest/sprites/${name}'),`);
  }
  lines.push(`  ${kind}: [`, ...frames, '  ],');
}
await browser.close();
server.close();
fs.rmSync(work, { recursive: true, force: true });
fs.writeFileSync(
  path.join(root, 'src', 'avatar3d', 'chests.generated.ts'),
  [
    '// Written by scripts/render-chest-sprites.mjs: do not edit. Each chest from shut to wide open.',
    '',
    "import type { ImageSourcePropType } from 'react-native';",
    '',
    'export const CHEST_SPRITES: Record<string, ImageSourcePropType[]> = {',
    ...lines,
    '};',
    '',
  ].join('\n'),
);
console.log(`${Object.keys(KINDS).length * FRAMES} pictures in ${path.relative(root, out)}`);
