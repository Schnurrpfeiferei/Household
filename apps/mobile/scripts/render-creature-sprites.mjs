// Draws a picture of each creature from its model in assets/creatures/export (#306), so phones and
// every flat place (collection, battles, the chest opening without WebGL) show the real creature.
// Run it again after a creature model changes:
//
//   node scripts/render-creature-sprites.mjs
//
// It writes assets/creatures/sprites/*.png and src/creatures3d/sprites.generated.ts.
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
const creatures = path.join(root, 'assets', 'creatures');
const models = path.join(creatures, 'export');
const out = path.join(creatures, 'sprites');
const order = Object.keys(JSON.parse(fs.readFileSync(path.join(creatures, 'prompts.json'), 'utf8')).species);
const species = order.filter((s) => fs.existsSync(path.join(models, `${s}.glb`)));

const work = fs.mkdtempSync(path.join(os.tmpdir(), 'creatures-'));
execFileSync('bun', ['build', path.join(root, 'scripts', 'sprites', 'creature-page.ts'), '--outfile', path.join(work, 'page.js'), '--target', 'browser'], { stdio: 'inherit' });
fs.writeFileSync(path.join(work, 'index.html'), '<!doctype html><meta charset="utf-8"><body><script src="/page.js"></script></body>');
const server = http.createServer((req, res) => {
  const url = decodeURIComponent(req.url.split('?')[0]);
  const file = url.startsWith('/assets/creatures/') ? path.join(creatures, url.slice('/assets/creatures/'.length)) : path.join(work, url === '/' ? 'index.html' : url);
  if (!file.startsWith(creatures) && !file.startsWith(work)) return res.writeHead(403).end();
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
for (const key of species) {
  const url = await page.evaluate((s) => window.creature(s), key);
  fs.writeFileSync(path.join(out, `${key}.png`), Buffer.from(url.split(',')[1], 'base64'));
  lines.push(`  ${key}: require('../../assets/creatures/sprites/${key}.png'),`);
}
await browser.close();
server.close();
fs.rmSync(work, { recursive: true, force: true });
fs.writeFileSync(
  path.join(root, 'src', 'creatures3d', 'sprites.generated.ts'),
  [
    '// Written by scripts/render-creature-sprites.mjs: do not edit. A picture of each creature that has a model.',
    '',
    "import type { ImageSourcePropType } from 'react-native';",
    '',
    'export const CREATURE_SPRITES: Record<string, ImageSourcePropType> = {',
    ...lines,
    '};',
    '',
  ].join('\n'),
);
console.log(`${species.length} pictures in ${path.relative(root, out)}`);
