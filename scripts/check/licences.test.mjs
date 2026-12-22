import assert from 'node:assert/strict';
import { test } from 'node:test';
import { unknownLicences } from './licences.mjs';

test('names shipped packages without an allowed licence and ignores tools', () => {
  const packages = {
    '': { license: 'MIT' },
    'node_modules/react': { license: 'MIT' },
    'node_modules/tool': { license: 'GPL-3.0', dev: true },
    'node_modules/odd': { license: 'GPL-3.0' },
    'node_modules/none': {},
  };
  assert.deepEqual(unknownLicences({ packages }), ['odd: GPL-3.0', 'none: no licence']);
});
