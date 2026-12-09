// Draws the pictures phones use for the 3D avatar, from the same models and the
// same code as the web: React Native has no WebGL here yet (decision 175), so a
// phone stacks these layers, from the back: the body in a skin tone,
// shoes, bottoms, a top, hair in a colour and, in front of the hair, a face. It also draws the tile of
// every piece of clothing. Run it again after an item or a colour is added:
//
//   node scripts/render-avatar-sprites.mjs
//
// It writes assets/avatar3d/sprites/*.png and src/avatar3d/sprites.generated.ts, whose
// names (`body:f4c7a4`, `underwear:f2f2ee`, `item:top_hoodie_red`, `hair:hair_short:7a4e32`, `face:face_friendly`,
// `tile:top_hoodie_red`) src/avatar3d/layers.ts builds from a look.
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
const assets = path.join(root, 'assets', 'avatar3d');
const out = path.join(assets, 'sprites');
const manifest = JSON.parse(fs.readFileSync(path.join(assets, 'export', 'manifest.json'), 'utf8'));

// The size of a layer: every layer is drawn from the same camera, so they stack.
const WIDTH = 360;
const HEIGHT = 504;

const work = fs.mkdtempSync(path.join(os.tmpdir(), 'sprites-'));
execFileSync('bun', ['build', path.join(root, 'scripts', 'sprites', 'page.ts'), '--outfile', path.join(work, 'page.js'), '--target', 'browser'], { stdio: 'inherit' });
fs.writeFileSync(path.join(work, 'index.html'), '<!doctype html><meta charset="utf-8"><body><script src="/page.js"></script></body>');

const types = { '.js': 'text/javascript', '.html': 'text/html', '.png': 'image/png', '.glb': 'model/gltf-binary' };
const server = http.createServer((req, res) => {
  const url = decodeURIComponent(req.url.split('?')[0]);
  const file = url.startsWith('/assets/avatar3d/') ? path.join(assets, url.slice('/assets/avatar3d/'.length)) : path.join(work, url === '/' ? 'index.html' : url);
  if (!file.startsWith(assets) && !file.startsWith(work)) return res.writeHead(403).end();
  fs.readFile(file, (error, data) => {
    if (error) return res.writeHead(404).end();
    res.writeHead(200, { 'content-type': types[path.extname(file)] ?? 'application/octet-stream' }).end(data);
  });
});
await new Promise((resolve) => server.listen(0, '127.0.0.1', resolve));

const browser = await chromium.launch({ args: ['--use-angle=swiftshader', '--use-gl=angle', '--enable-unsafe-swiftshader', '--ignore-gpu-blocklist'] });
const page = await browser.newPage();
page.on('pageerror', (e) => console.error(e));
await page.goto(`http://127.0.0.1:${server.address().port}/`);
await page.evaluate(() => window.start());

fs.rmSync(out, { recursive: true, force: true });
fs.mkdirSync(out, { recursive: true });
const written = [];
const save = async (name, dataUrl, key) => {
  fs.writeFileSync(path.join(out, name), Buffer.from(dataUrl.split(',')[1], 'base64'));
  written.push([key, name]);
};
const layer = (spec) => page.evaluate((s) => window.layer(s), { width: WIDTH, height: HEIGHT, ...spec });
const slug = (hex) => hex.replace('#', '').toLowerCase();

const items = manifest.items.filter((item) => item.slot !== 'face');
// A face sits in front of the hair, so it is a layer of its own.
for (const face of manifest.items.filter((item) => item.slot === 'face')) await save(`${face.id}.png`, await layer({ look: { face: face.id }, body: false }), `face:${face.id}`);
// The body in every skin tone, and without the feet for shoes that cover them.
const hidesFeet = items.some((item) => item.hides.includes('feet'));
for (const skin of manifest.colors.skin.options) {
  await save(`body-${slug(skin)}.png`, await layer({ look: { skin }, body: true }), `body:${slug(skin)}`);
  if (hidesFeet) await save(`body-${slug(skin)}-nofeet.png`, await layer({ look: { skin, shoes: items.find((item) => item.hides.includes('feet')).id }, body: true, bare: items.find((item) => item.hides.includes('feet')).file }), `body:${slug(skin)}:nofeet`);
}
// The underwear in every colour, over the body.
for (const color of manifest.colors.underwear.options) await save(`underwear-${slug(color)}.png`, await layer({ look: { underwearColor: color }, body: false, underwear: true }), `underwear:${slug(color)}`);
for (const item of items) {
  if (item.slot === 'hair') {
    for (const color of manifest.colors.hair.options) await save(`hair-${item.id}-${slug(color)}.png`, await layer({ look: { hair: item.id, hairColor: color }, body: false }), `hair:${item.id}:${slug(color)}`);
  } else {
    await save(`${item.id}.png`, await layer({ look: { [item.slot]: item.id }, body: false }), `item:${item.id}`);
    await save(`tile-${item.id}.png`, await page.evaluate((id) => window.tile(id), item.id), `tile:${item.id}`);
  }
}
await browser.close();
server.close();
fs.rmSync(work, { recursive: true, force: true });
const module = [
  '// Written by scripts/render-avatar-sprites.mjs: do not edit. The pictures a phone stacks',
  '// to show the avatar (see layers.ts and pictures.native.tsx).',
  '',
  "import type { ImageSourcePropType } from 'react-native';",
  '',
  `export const SPRITE_SIZE = { width: ${WIDTH}, height: ${HEIGHT} } as const;`,
  '',
  'export const SPRITES: Record<string, ImageSourcePropType> = {',
  ...written.map(([key, name]) => `  '${key}': require('../../assets/avatar3d/sprites/${name}'),`),
  '};',
  '',
].join('\n');
fs.writeFileSync(path.join(root, 'src', 'avatar3d', 'sprites.generated.ts'), module);
console.log(`${written.length} pictures in ${path.relative(root, out)}`);
