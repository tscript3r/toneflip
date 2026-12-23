import { expect, test } from 'vitest';
import type { State } from '../protocol';
import { model, monitorsOf, RACING, sample, TARKOV } from '../test/sample';
import { statusOf } from './status';

const NO_MONITOR = 'No monitor may be changed yet.';

/** Both monitors may be changed, and each shows its own profile. */
function two(changes: Partial<State>, asusProfile = TARKOV, lenovoProfile = TARKOV) {
  const state = sample(changes);
  const [asus, lenovo] = monitorsOf(state);
  Object.assign(asus, { profile: asusProfile });
  Object.assign(lenovo, { profile: lenovoProfile, allowed: true });
  return state;
}

test.each<[string, State, string, string]>([
  ['no game', sample(), 'Desktop is on', 'No added program is visible on the XG27ACMG.'],
  ['no game on two monitors', two({}), 'Desktop is on', 'No added program is visible on the XG27ACMG or the T24h-20.'],
  [
    'a game',
    two({ active: TARKOV, reason: 'game' }, TARKOV, RACING),
    'Escape from Tarkov is on',
    'The program is visible on the XG27ACMG.',
  ],
  [
    'a game on two monitors',
    two({ active: TARKOV, reason: 'game' }),
    'Escape from Tarkov is on',
    'The program is visible on the XG27ACMG and the T24h-20.',
  ],
  [
    'a program that only runs',
    two({ active: TARKOV, reason: 'running' }, TARKOV, RACING),
    'Escape from Tarkov is on',
    'It stays on the XG27ACMG until the program ends.',
  ],
  [
    'a pick',
    sample({ active: TARKOV, reason: 'picked' }),
    'Escape from Tarkov is on',
    'You picked it. It stays until an added program appears or disappears.',
  ],
  [
    'a live preview',
    sample({ active: TARKOV, reason: 'showing' }),
    'Showing Escape from Tarkov',
    'You see every change live until you stop.',
  ],
  ['a pause', sample({ reason: 'paused' }), 'Paused', 'The monitor stays as it is until you turn this back on.'],
])('describes %s', (_, state, title, text) => {
  expect(statusOf(state)).toEqual({ title, text });
});

test.each(['no-game', 'picked', 'showing', 'paused'] as const)('says so if no monitor may be changed: %s', (reason) => {
  const state = sample({ reason });
  for (const monitor of state.monitors) monitor.allowed = false;
  expect(statusOf(state).text).toBe(NO_MONITOR);
});

test('names two equal monitors once', () => {
  const state = two({});
  Object.assign(monitorsOf(state)[1], { model: model('AUS1B5E'), shortName: 'XG27ACMG' });
  expect(statusOf(state).text).toBe('No added program is visible on the XG27ACMG.');
});
