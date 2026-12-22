import assert from 'node:assert/strict';
import { test } from 'node:test';
import { start, until } from './toneflip.mjs';

test('the tray program starts and ends', async (t) => {
  assert.equal(await start(t, 'toneflip').ended, 0);
});

test('the window shows its page and ends together with the tray program', async (t) => {
  const window = start(t, 'toneflip-window');
  const page = await window.page();
  await page.getByRole('heading', { name: 'Toneflip' }).waitFor();
  await until('the page to report in', () => window.messages.some((message) => message.type === 'ready'));
  window.program.stdin.end();
  assert.equal(await window.ended, 0);
});
