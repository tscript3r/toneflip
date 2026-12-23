import { render, screen } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { beforeEach, expect, test, vi } from 'vitest';
import { monitorsOf, sample } from '../test/sample';
import { fakeTauri } from '../test/tauri';
import { FirstStart } from './FirstStart';

let tauri: ReturnType<typeof fakeTauri>;
const onAddGame = vi.fn();

beforeEach(() => {
  tauri = fakeTauri();
  vi.clearAllMocks();
});

const monitors = () => screen.getAllByRole('listitem').map(({ textContent }) => textContent);

test('shows the monitors that are ready', () => {
  render(<FirstStart state={sample()} onAddGame={onAddGame} />);
  expect(screen.getByRole('heading', { level: 1 }).textContent).toBe('Both monitors are ready');
  expect(monitors()).toEqual(['1ASUS ROG Strix XG27ACMGFull support', '2Lenovo ThinkVision T24h-20Standard settings']);
  expect(screen.getAllByRole('img', { name: 'Ready' })).toHaveLength(2);
});

test('says that a model was not tested', () => {
  const state = sample();
  monitorsOf(state)[1].support = 'untested';
  render(<FirstStart state={state} onAddGame={onAddGame} />);
  expect(monitors()[1]).toBe('2Lenovo ThinkVision T24h-20Full settings, not tested on this model');
});

test('shows a monitor that does not answer, and the problem', async () => {
  const state = sample({ problems: [{ type: 'silent', monitor: 'XG27ACMG' }] });
  monitorsOf(state)[0].answers = false;
  render(<FirstStart state={state} onAddGame={onAddGame} />);
  expect(screen.getByRole('heading', { level: 1 }).textContent).toBe('Not every monitor answers');
  expect(monitors()[0]).toBe('1ASUS ROG Strix XG27ACMGDoes not answer');
  expect(screen.getAllByRole('img', { name: 'Ready' })).toHaveLength(1);
  await userEvent.click(screen.getByRole('button', { name: 'Try again' }));
  expect(tauri.sent).toEqual([{ type: 'look-again' }]);
});

test('starts with Windows or not', async () => {
  render(<FirstStart state={sample()} onAddGame={onAddGame} />);
  await userEvent.click(screen.getByRole('switch', { name: 'Start with Windows' }));
  expect(tauri.sent).toEqual([{ type: 'autostart', on: false }]);
});

test('ends with the first game or without', async () => {
  render(<FirstStart state={sample()} onAddGame={onAddGame} />);
  await userEvent.click(screen.getByRole('button', { name: 'Later' }));
  expect(tauri.sent).toEqual([{ type: 'welcomed' }]);
  expect(onAddGame).not.toHaveBeenCalled();
  await userEvent.click(screen.getByRole('button', { name: 'Add your first program' }));
  expect(tauri.sent).toEqual([{ type: 'welcomed' }, { type: 'welcomed' }]);
  expect(onAddGame).toHaveBeenCalledOnce();
});
