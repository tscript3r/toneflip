import assert from 'node:assert/strict';
import { join } from 'node:path';
import { test } from 'node:test';
import { texts } from './libraries.mjs';
import { licencePage } from './licence-page.mjs';

test('libraries with the same text share one entry', () => {
  const library = (name, ...texts) => ({ name, version: '1.0.0', licence: 'MIT', source: `https://${name}`, texts });
  const page = licencePage([library('one', 'Free  to\nuse'), library('two', 'Free to use'), library('three', 'a < b')]);
  assert.equal(page.match(/<details>/g).length, 2);
  assert.match(page, /<summary>one, two <small>MIT<\/small>/);
  assert.match(page, /<a href="https:\/\/two">two 1.0.0<\/a>/);
  assert.match(page, /a &lt; b/);
});

test('a library without a licence text stops the build', () => {
  const folderWithout = join(import.meta.dirname, 'licences');
  assert.throws(() => texts('unknown', 'MIT', folderWithout), /unknown has no licence text/);
  assert.match(texts('webview2-com', 'MIT', folderWithout)[0], /Bill Avery/);
});
