import { render, screen, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { beforeEach, expect, test, vi } from 'vitest';
import type { State } from '../protocol';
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
  'When no added program is visible',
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
  expect(rowsOf(asus())).toEqual(ROWS.slice(0, 3));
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
  expect(rowsOf(lenovo())).toEqual(ROWS);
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
