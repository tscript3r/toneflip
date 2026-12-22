import assert from 'node:assert/strict';
import { test } from 'node:test';
import { drawPngs } from './draw.mjs';
import { packIco } from './ico.mjs';
import { APP_SIZES, appIcon, TASKBARS, TRAY_SIZES, TRAY_STATES, trayIcon } from './shapes.mjs';

const pngWidth = (png) => png.readUInt32BE(16);

test('every icon is drawn at its own size', () => {
  const icons = Object.fromEntries(APP_SIZES.map((size) => [`app-${size}`, { size, svg: appIcon(size) }]));
  for (const taskbar of Object.keys(TASKBARS))
    for (const state of TRAY_STATES)
      for (const size of TRAY_SIZES)
        icons[`${taskbar}-${state}-${size}`] = { size, svg: trayIcon(size, state, taskbar) };

  const pngs = drawPngs(icons);

  assert.deepEqual(Object.keys(pngs).sort(), Object.keys(icons).sort());
  for (const [name, { size }] of Object.entries(icons)) assert.equal(pngWidth(pngs[name]), size, name);
  for (const taskbar of Object.keys(TASKBARS))
    for (const size of TRAY_SIZES) {
      const looks = new Set(TRAY_STATES.map((state) => pngs[`${taskbar}-${state}-${size}`].toString('base64')));
      assert.equal(looks.size, TRAY_STATES.length, `tray states look the same on ${taskbar} at ${size}`);
    }
});

test('a broken drawing is reported, not written as an empty file', () => {
  assert.throws(() => drawPngs({ broken: { size: 16, svg: '<svg' } }), /Not drawn: broken/);
});

test('the .ico file points at each image', () => {
  const images = [
    { size: 16, png: Buffer.from('small') },
    { size: 256, png: Buffer.from('the large one') },
  ];

  const ico = packIco(images);

  assert.deepEqual([ico.readUInt16LE(0), ico.readUInt16LE(2), ico.readUInt16LE(4)], [0, 1, 2]);
  images.forEach(({ size, png }, index) => {
    const at = 6 + 16 * index;
    const [length, offset] = [ico.readUInt32LE(at + 8), ico.readUInt32LE(at + 12)];
    assert.equal(ico[at] || 256, size);
    assert.deepEqual(ico.subarray(offset, offset + length), png);
  });
});
