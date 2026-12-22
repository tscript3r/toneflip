import { expect, test } from 'vitest';
import type { Problem } from '../protocol';
import { TARKOV } from '../test/sample';
import { fakeTauri } from '../test/tauri';
import { explain } from './explain';

const LOOK_AGAIN = { type: 'look-again' };
const open = (target: string) => ['open', { target, file: undefined }];

test.each<[Problem, string, string, string, unknown]>([
  [
    { type: 'silent', monitor: 'XG27ACMG' },
    'The XG27ACMG does not answer',
    'Turn it on and check that DDC/CI is on in its own menu. Profiles wait until it answers.',
    'Try again',
    LOOK_AGAIN,
  ],
  [
    { type: 'not-back', monitor: 'XG27ACMG', profile: TARKOV },
    'The Desktop profile is not back yet',
    'The monitor still shows Escape from Tarkov. Toneflip tries again as soon as the monitor answers.',
    'Try now',
    LOOK_AGAIN,
  ],
  [
    { type: 'refused', monitor: 'XG27ACMG', settings: ['Gamma'] },
    'The XG27ACMG did not take Gamma',
    'It may lock this setting right now, for example in HDR. Everything else is on.',
    'Try again',
    LOOK_AGAIN,
  ],
  [
    { type: 'refused', monitor: 'XG27ACMG', settings: ['Gamma', 'Shadow Boost', 'Vibrance'] },
    'The XG27ACMG did not take Gamma, Shadow Boost and Vibrance',
    'It may lock these settings right now, for example in HDR. Everything else is on.',
    'Try again',
    LOOK_AGAIN,
  ],
  [
    { type: 'hdr', monitor: 'XG27ACMG' },
    'HDR is on',
    'This monitor may lock its picture settings until you turn HDR off.',
    'Open Windows settings',
    open('display-settings'),
  ],
  [
    { type: 'nvidia', setting: 'gamma', level: 120 },
    'NVIDIA’s own gamma is 1.20',
    'Colours are off before any profile starts. Set gamma to 1.00 in the NVIDIA panel.',
    'Open NVIDIA panel',
    open('nvidia-panel'),
  ],
  [
    { type: 'nvidia', setting: 'brightness', level: 120 },
    'NVIDIA’s own brightness is not neutral',
    'Colours are off before any profile starts. Set brightness to 50% in the NVIDIA panel.',
    'Open NVIDIA panel',
    open('nvidia-panel'),
  ],
  [
    { type: 'broken-config', kept: 'config-broken.toml' },
    'Your profiles could not be read',
    'Toneflip started again with the Desktop profile. The old file is kept as config-broken.toml.',
    'Open folder',
    open('folder'),
  ],
  [
    { type: 'not-saved', why: 'the disk is full' },
    'Your changes are not saved',
    'The disk is full. Toneflip keeps trying.',
    'Open folder',
    open('folder'),
  ],
  [
    { type: 'not-saved', why: 'Access is denied.' },
    'Your changes are not saved',
    'Access is denied. Toneflip keeps trying.',
    'Open folder',
    open('folder'),
  ],
])('explains %o and helps', (problem, title, text, button, help) => {
  const { sent, calls } = fakeTauri();
  const { act, ...words } = explain(problem);
  expect(words).toEqual({ title, text, button });
  act();
  expect([...sent, ...calls]).toEqual([help]);
});
