import { expect, test } from 'vitest';
import type { Graphics } from './protocol';
import { monitorsOf, sample } from './test/sample';
import { area, toneOf } from './tone';
import { NEUTRAL, viewOf, viewOfLook } from './view';

const state = sample();
const [asus] = monitorsOf(state);
const card = (changes: Partial<Graphics>) =>
  toneOf({ mode: undefined, settings: [], graphics: { ...NEUTRAL, on: true, ...changes } });

test('draws the curves of the design', () => {
  const paths = state.profiles.map((profile) => area(toneOf(viewOf(state, profile, asus))));
  expect(paths).toEqual([
    'M0 36 L0 36.0 L3 33.0 L6 30.0 L9 27.0 L12 24.0 L15 21.0 L18 18.0 L21 15.0 L24 12.0 L27 9.0 L30 6.0 L33 3.0 L36 0.0 L36 36 Z',
    'M0 36 L0 36.0 L3 28.7 L6 23.8 L9 20.2 L12 17.4 L15 15.1 L18 13.1 L21 11.2 L24 9.2 L27 7.1 L30 4.8 L33 2.5 L36 0.0 L36 36 Z',
    'M0 36 L0 36.0 L3 30.5 L6 26.4 L9 23.0 L12 20.1 L15 17.6 L18 15.2 L21 12.8 L24 10.4 L27 8.0 L30 5.4 L33 2.7 L36 0.0 L36 36 Z',
    'M0 36 L0 36.0 L3 32.1 L6 28.7 L9 25.6 L12 22.7 L15 19.9 L18 17.2 L21 14.4 L24 11.7 L27 8.8 L30 5.9 L33 3.0 L36 0.0 L36 36 Z',
    'M0 36 L0 36.0 L3 34.1 L6 31.7 L9 29.0 L12 26.2 L15 23.2 L18 20.1 L21 17.0 L24 13.7 L27 10.4 L30 7.0 L33 3.5 L36 0.0 L36 36 Z',
  ]);
});

test('is steeper with more contrast than neutral, and never leaves the range', () => {
  const look = asus.looks.find(({ name }) => name === 'More contrast');
  const tone = toneOf(viewOfLook(asus, { ...look, settings: look?.settings ?? {}, graphics: NEUTRAL }));
  expect([0, 0.25, 0.5, 0.75, 1].map(tone)).toEqual([0, 0.2375, 0.5, 0.7625, 1]);
});

test('says nothing about contrast as long as its level is not known', () => {
  const view = viewOfLook({ ...asus, modes: [], levels: {} }, { settings: {}, graphics: NEUTRAL });
  expect(toneOf(view)(0.25)).toBe(0.25);
});

// The same numbers as in the tests of ramp.rs, and one between its ends.
test.each([
  [{ gamma: 2 }, 64, 32832],
  [{ brightness: 100 }, 0, 13107],
  [{ contrast: 0 }, 64, 19712],
  [{ contrast: 100 }, 0, 0],
  [{ contrast: 100 }, 64, 12368],
  [{ contrast: 100 }, 255, 65535],
])('computes the graphics card like its ramp: %o', (changes, step, expected) => {
  expect(Math.round(65535 * card(changes)(step / 255))).toBe(expected);
});

test('leaves the graphics card out while it is off', () => {
  expect(card({ on: false, gamma: 2 })(0.3)).toBeCloseTo(0.3);
});

test('sends what comes out of the graphics card through the monitor', () => {
  const graphics = { ...NEUTRAL, on: true, gamma: 2 };
  const look = { mode: asus.modes[6]?.level, settings: {}, graphics };
  const both = toneOf(viewOfLook(asus, look));
  const monitor = toneOf(viewOfLook(asus, { ...look, graphics: NEUTRAL }));
  expect(both(0.25)).toBeCloseTo(monitor(0.5));
});
