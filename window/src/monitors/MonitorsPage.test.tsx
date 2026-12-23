import { render, screen, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { beforeEach, expect, test, vi } from 'vitest';
import type { State, Test } from '../protocol';
import { monitorsOf, sample } from '../test/sample';
import { fakeTauri } from '../test/tauri';
import { MonitorsPage } from './MonitorsPage';

let tauri: ReturnType<typeof fakeTauri>;
const onOpenDesktop = vi.fn();

beforeEach(() => {
  tauri = fakeTauri();
  vi.clearAllMocks();
});

const show = (state: State) => render(<MonitorsPage state={state} onOpenDesktop={onOpenDesktop} />);
const card = (name: string) => screen.getByRole('heading', { name }).closest('section') as HTMLElement;
const asus = () => card('ASUS ROG Strix XG27ACMG');
const lenovo = () => card('Lenovo ThinkVision T24h-20');
const ROWS = [
  'Profiles may change this monitor',
  'When no other profile is on',
  'Test this model',
  'Testing this model',
  'Check the names of the picture modes',
  'Connection',
  'Add this model for everyone',
];
const rowsOf = (card: HTMLElement) => ROWS.filter((row) => within(card).queryByText(row));

test('looks for monitors again', async () => {
  show(sample());
  await userEvent.click(screen.getByRole('button', { name: 'Look again' }));
  expect(tauri.sent).toEqual([{ type: 'look-again' }]);
});

test('shows a described monitor', async () => {
  show(sample());
  const { getByText, getByRole, getAllByRole } = within(asus());
  expect(getByText('Full support')).toBeDefined();
  expect(getByText('Nine picture modes. Each one remembers its own settings.')).toBeDefined();
  expect(getAllByRole('listitem').at(0)?.textContent).toBe('Picture mode');
  expect(rowsOf(asus())).toEqual(['Profiles may change this monitor', 'When no other profile is on', 'Connection']);
  expect(asus().querySelector('svg')?.getAttribute('width')).toBe('150');
  expect(asus().querySelector('text')?.textContent).toBe('1');

  await userEvent.click(getByRole('switch', { name: 'Profiles may change the XG27ACMG' }));
  expect(tauri.sent).toEqual([{ type: 'allow', model: 'AUS1B5E', on: false }]);
  await userEvent.click(getByRole('button', { name: 'Desktop profile' }));
  expect(onOpenDesktop).toHaveBeenCalledOnce();
});

test('shows a monitor without a description', () => {
  show(sample());
  expect(within(lenovo()).getByText('Standard settings')).toBeDefined();
  expect(rowsOf(lenovo())).toEqual(['Profiles may change this monitor', 'Add this model for everyone']);
  expect(lenovo().querySelector('svg')?.getAttribute('width')).toBe('132');
});

test('shows other rows when a monitor may be changed or not', () => {
  const state = sample();
  for (const monitor of state.monitors) monitor.allowed = !monitor.allowed;
  show(state);
  expect(rowsOf(asus())).toEqual(['Profiles may change this monitor', 'Connection']);
  expect(rowsOf(lenovo())).toEqual([
    'Profiles may change this monitor',
    'When no other profile is on',
    'Connection',
    'Add this model for everyone',
  ]);
});

test('offers a test for a model that was not tested', () => {
  const state = sample();
  monitorsOf(state)[1].support = 'untested';
  show(state);
  const { getByText, getByRole } = within(lenovo());
  expect(getByText('Full settings, not tested on this model').dataset.full).toBe('false');
  expect(lenovo().querySelector('svg')?.getAttribute('width')).toBe('132');
  expect(rowsOf(lenovo())).toEqual([
    'Profiles may change this monitor',
    'Test this model',
    'Add this model for everyone',
  ]);
  expect(getByRole('button', { name: 'Make a report' })).toBeDefined();
});

test('shows a model that the user has tested like a described one', () => {
  const state = sample();
  monitorsOf(state)[1].support = 'measured';
  show(state);
  const { getByText, getByRole } = within(lenovo());
  expect(getByText('Full support').dataset.full).toBe('true');
  expect(lenovo().querySelector('svg')?.getAttribute('width')).toBe('150');
  expect(rowsOf(lenovo())).toEqual(['Profiles may change this monitor', 'Connection', 'Add this model for everyone']);
  expect(getByRole('button', { name: 'Open folder' })).toBeDefined();
});

test.each<[Test, title: string]>([
  [{ step: 'running', done: 1, total: 9 }, 'Testing this model'],
  [{ step: 'stopping' }, 'Testing this model'],
  [{ step: 'naming', modes: [] }, 'Check the names of the picture modes'],
])('asks a monitor nothing else during its test, and starts no other one: %o', (test, title) => {
  const state = sample();
  const [asusMonitor, lenovoMonitor] = monitorsOf(state);
  Object.assign(asusMonitor, { support: 'untested', test });
  lenovoMonitor.support = 'untested';
  show(state);
  expect(rowsOf(asus())).toEqual(['Profiles may change this monitor', 'When no other profile is on', title]);
  expect(within(lenovo()).getByRole<HTMLButtonElement>('button', { name: 'Test my monitor' }).disabled).toBe(true);
});

test('shows every row again after a failed test, and other monitors can be tested', () => {
  const state = sample();
  const [asusMonitor, lenovoMonitor] = monitorsOf(state);
  Object.assign(asusMonitor, { support: 'untested', test: { step: 'failed', why: 'busy' } });
  lenovoMonitor.support = 'untested';
  show(state);
  expect(rowsOf(asus())).toEqual([
    'Profiles may change this monitor',
    'When no other profile is on',
    'Test this model',
    'Connection',
    'Add this model for everyone',
  ]);
  for (const button of screen.getAllByRole<HTMLButtonElement>('button', { name: 'Test my monitor' }))
    expect(button.disabled).toBe(false);
});

test('explains a monitor that takes no commands', () => {
  const state = sample();
  Object.assign(monitorsOf(state)[1], { settings: [], looks: [], answers: false, time: null });
  show(state);
  const { getByText, queryByRole } = within(lenovo());
  expect(getByText('Does not answer')).toBeDefined();
  expect(
    getByText(
      'This monitor does not take commands from the PC. If its own menu has a DDC/CI setting, turn it on and look again.',
    ),
  ).toBeDefined();
  expect(queryByRole('switch')).toBeNull();
  expect(rowsOf(lenovo())).toEqual([]);
});

test('shows problems', () => {
  show(sample({ problems: [{ type: 'silent', monitor: 'XG27ACMG' }] }));
  expect(screen.getByRole('heading', { name: 'The XG27ACMG does not answer' })).toBeDefined();
});

test('doesn’t look for monitors during a test, because that would end it', () => {
  const state = sample();
  const page = () => <MonitorsPage state={state} onOpenDesktop={() => {}} />;
  const { rerender } = render(page());
  const button = screen.getByRole<HTMLButtonElement>('button', { name: 'Look again' });
  expect(button.disabled).toBe(false);
  Object.assign(monitorsOf(state)[0], { support: 'untested', test: { step: 'running', done: 1, total: 9 } });
  rerender(page());
  expect(button.disabled).toBe(true);
  expect(screen.queryByRole('button', { name: 'Make a report' })).toBeNull();
});
