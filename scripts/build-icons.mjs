// Writes every app and tray icon to assets/icons. Run: node scripts/build-icons.mjs
import { mkdirSync, writeFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { drawPngs } from './icons/draw.mjs';
import { packIco } from './icons/ico.mjs';
import { APP_SIZES, appIcon, TASKBARS, TRAY_SIZES, TRAY_STATES, trayIcon } from './icons/shapes.mjs';

const OUT = join(dirname(fileURLToPath(import.meta.url)), '..', 'assets', 'icons');

const icons = {};
for (const size of APP_SIZES) icons[`app/icon-${size}`] = { size, svg: appIcon(size) };
for (const taskbar of Object.keys(TASKBARS))
  for (const state of TRAY_STATES)
    for (const size of TRAY_SIZES)
      icons[`tray/${taskbar}/${state}-${size}`] = { size, svg: trayIcon(size, state, taskbar) };

const pngs = drawPngs(icons);
for (const [name, png] of Object.entries(pngs)) {
  const file = join(OUT, `${name}.png`);
  mkdirSync(dirname(file), { recursive: true });
  writeFileSync(file, png);
}
const icoSizes = APP_SIZES.filter((size) => size <= 256); // the largest size an .ico can hold
writeFileSync(join(OUT, 'app', 'icon.svg'), `${appIcon(512)}\n`);
writeFileSync(join(OUT, 'app', 'icon.ico'), packIco(icoSizes.map((size) => ({ size, png: pngs[`app/icon-${size}`] }))));
console.log(`${Object.keys(pngs).length} PNG files, icon.svg and icon.ico written to ${OUT}`);
