import { render, screen } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { beforeEach, expect, test } from 'vitest';
import { level } from '../test/sample';
import { fakeTauri } from '../test/tauri';
import { ModeNames } from './ModeNames';

let tauri: ReturnType<typeof fakeTauri>;

beforeEach(() => {
  tauri = fakeTauri();
});

/** Every state from the tray program has new objects. */
const names = () => (
  <ModeNames
    modes={[
      { level: level(1), name: 'Cinema' },
      { level: level(7), name: 'FPS' },
    ]}
  />
);
const field = (at: number) => screen.getByRole<HTMLInputElement>('textbox', { name: `Name of picture mode ${at}` });
const save = () => screen.getByRole<HTMLButtonElement>('button', { name: 'Save' });

test('shows a picture mode', async () => {
  render(names());
  await userEvent.click(screen.getByRole('button', { name: 'Show picture mode 2' }));
  expect(tauri.sent).toEqual([{ type: 'show-mode', level: 7 }]);
});

test('saves all names in order, and keeps them when a new state arrives', async () => {
  const { rerender } = render(names());
  expect(field(1).value).toBe('Cinema');
  await userEvent.clear(field(2));
  await userEvent.type(field(2), 'Shooter');
  rerender(names());
  expect(field(2).value).toBe('Shooter');
  await userEvent.click(save());
  expect(tauri.sent).toEqual([{ type: 'name-modes', names: ['Cinema', 'Shooter'] }]);
});

test('needs a short name for every mode', async () => {
  render(names());
  await userEvent.clear(field(1));
  await userEvent.type(field(1), '  ');
  expect(save().disabled).toBe(true);
  await userEvent.type(field(1), 'x'.repeat(40));
  expect(field(1).value).toHaveLength(30);
  expect(save().disabled).toBe(false);
});

test('discards the result', async () => {
  render(names());
  await userEvent.click(screen.getByRole('button', { name: 'Discard' }));
  expect(tauri.sent).toEqual([{ type: 'stop-test' }]);
});
