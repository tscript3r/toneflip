import assert from 'node:assert/strict';
import { test } from 'node:test';
import { asksForUserRights, brokenByTray, pressesKeys } from './promises.mjs';

test('finds a forbidden function in either text encoding', () => {
  assert.deepEqual(brokenByTray(Buffer.from('..GetForegroundWindow..')), []);
  assert.deepEqual(brokenByTray(Buffer.from('..OpenProcess..')), ['OpenProcess']);
  assert.deepEqual(brokenByTray(Buffer.from('SendInput', 'utf16le')), ['SendInput']);
  assert.deepEqual(brokenByTray(Buffer.from('WS2_32.dll TONEFLIP_FAKE')), ['ws2_32', 'TONEFLIP_FAKE']);
});

test('normal user rights must be asked for by name', () => {
  assert.equal(asksForUserRights(Buffer.from('<x level="asInvoker" uiAccess="false"/>')), true);
  assert.equal(asksForUserRights(Buffer.from('nothing')), false);
  assert.equal(asksForUserRights(Buffer.from('level="asInvoker" level="requireAdministrator"')), false);
});

test("finds the calls that lead to Tauri's fake key press", () => {
  for (const line of [
    'window.set_focus()',
    'getCurrentWindow().setFocus()',
    'core:window:allow-set-focus',
    '.fullscreen(true)',
  ])
    assert.equal(pressesKeys(line), true, line);
  assert.equal(pressesKeys('SetForegroundWindow(hwnd)'), false);
});
