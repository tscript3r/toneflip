import { expect, test } from 'vitest';
import { DESKTOP, type State } from './protocol';
import { id, level, lookOf, monitorsOf, profileOf, RACING, sample, TARKOV } from './test/sample';
import { mainMonitor, type View, viewOf } from './view';

/** A row as one line: the setting, its level, and who decides. */
const rows = ({ settings }: View) =>
  settings.map(
    ({ setting, level, own, fixed }) => `${setting.id} ${level}${own ? ' own' : ''}${fixed ? ' fixed' : ''}`,
  );

const rowsOf = (state: State, name = TARKOV) => rows(viewOf(state, profileOf(state, name), state.monitors[0]));

test('shows a profile’s own levels, and the mode’s for the rest', () => {
  expect(rowsOf(sample())).toEqual([
    'gamma 80 own',
    'shadow-boost 3 own',
    'temperature 5',
    'blue-light-filter 0 fixed',
    'brightness 90 own',
    'contrast 80',
    'saturation 50',
    'vivid-pixel 50',
    'overdrive 10',
  ]);
});

test('shows red, green and blue only while the temperature is custom', () => {
  expect(rowsOf(sample(), RACING).slice(2, 6)).toEqual(['temperature 11', 'red 100', 'green 100', 'blue 100']);

  const state = sample();
  const [asus] = monitorsOf(state);
  lookOf(state, RACING, asus).settings[id('temperature')] = level(5);
  lookOf(state, TARKOV, asus).settings[id('temperature')] = level(11);
  expect(rowsOf(state, RACING)).not.toContain('red 100');
  expect(rowsOf(state)).toContain('red 100');
});

test('shows the mode’s level where the mode locks a setting, even if the profile has its own', () => {
  const state = sample();
  lookOf(state, DESKTOP, monitorsOf(state)[0]).settings[id('contrast')] = level(60);
  expect(rowsOf(state, DESKTOP)).toEqual([
    'gamma 120 own',
    'shadow-boost 0 fixed',
    'temperature 5 fixed',
    'blue-light-filter 0 fixed',
    'brightness 65 own',
    'contrast 80 fixed',
    'saturation 50 own',
    'vivid-pixel 50 own',
    'overdrive 10 own',
  ]);
});

test('fixes what the shown choice of another setting holds', () => {
  const state = sample();
  const [asus] = monitorsOf(state);
  const { settings } = lookOf(state, RACING, asus);
  Object.assign(settings, { 'blue-light-filter': 4, brightness: 70 });
  expect(rowsOf(state, RACING)).toContain('blue-light-filter 4 own');
  expect(rowsOf(state, RACING)).toContain('brightness 20 fixed');

  asus.settings.reverse();
  expect(rowsOf(state, RACING)).toContain('brightness 20 fixed');

  // The profile's own brightness was only out of sight.
  settings[id('blue-light-filter')] = level(3);
  expect(rowsOf(state, RACING)).toContain('brightness 70 own');
});

test('fixes what a choice holds that comes from the mode', () => {
  const state = sample();
  for (const mode of monitorsOf(state)[0].modes) mode.levels[id('blue-light-filter')] = level(4);
  expect(rowsOf(state, RACING)).toContain('blue-light-filter 4');
  expect(rowsOf(state, RACING)).toContain('brightness 20 fixed');
});

test('shows the monitor’s own levels if it has no picture modes', () => {
  const state = sample();
  const [, lenovo] = monitorsOf(state);
  lookOf(state, TARKOV, lenovo).settings[id('contrast')] = level(60);
  const view = viewOf(state, profileOf(state, TARKOV), lenovo);
  expect(view.mode).toBeUndefined();
  expect(rows(view)).toEqual(['temperature 5', 'brightness 75', 'contrast 60 own']);
});

test('takes the Desktop’s picture mode if a look has none', () => {
  const state = sample();
  const [asus] = monitorsOf(state);
  delete lookOf(state, TARKOV, asus).mode;
  expect(viewOf(state, profileOf(state, TARKOV), asus).mode?.name).toBe('sRGB');
});

test('knows no levels of a monitor that has only just been allowed', () => {
  const state = sample();
  const [asus] = monitorsOf(state);
  for (const profile of state.profiles) delete profile.looks[asus.model];
  const view = viewOf(state, profileOf(state, TARKOV), asus);
  expect(view.mode).toBeUndefined();
  expect(rows(view)[0]).toBe('gamma undefined');
  expect(view.graphics.on).toBe(false);
});

test('is empty without a monitor', () => {
  const state = sample({ monitors: [] });
  expect(mainMonitor(state)).toBeUndefined();
  expect(viewOf(state, profileOf(state, TARKOV), mainMonitor(state)).settings).toEqual([]);
});

test('takes the first monitor that may be changed, or else the first one', () => {
  const state = sample();
  const [asus, lenovo] = monitorsOf(state);
  expect(mainMonitor(state)).toBe(asus);
  Object.assign(asus, { allowed: false });
  expect(mainMonitor(state)).toBe(asus);
  Object.assign(lenovo, { allowed: true });
  expect(mainMonitor(state)).toBe(lenovo);
});
