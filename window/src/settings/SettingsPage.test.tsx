import { render, screen } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { beforeEach, expect, test } from 'vitest';
import { sample } from '../test/sample';
import { fakeTauri } from '../test/tauri';
import { About } from './About';
import { SettingsPage } from './SettingsPage';

let tauri: ReturnType<typeof fakeTauri>;

beforeEach(() => {
  tauri = fakeTauri();
});

test('changes the app’s own settings', async () => {
  render(<SettingsPage state={sample({ news: false })} />);
  expect(screen.getByRole<HTMLInputElement>('radio', { name: 'System' }).checked).toBe(true);
  await userEvent.click(screen.getByRole('switch', { name: 'Start with Windows' }));
  await userEvent.click(screen.getByRole('switch', { name: 'Tell me about new versions' }));
  await userEvent.click(screen.getByRole('radio', { name: 'Light' }));
  expect(tauri.sent).toEqual([
    { type: 'autostart', on: false },
    { type: 'news', on: true },
    { type: 'theme', theme: 'light' },
  ]);
});

test('says what the app touches', () => {
  render(<SettingsPage state={sample()} />);
  for (const name of ['It changes', 'It reads', 'It never', 'Games with anti-cheat'])
    expect(screen.getByRole('heading', { name })).toBeDefined();
});

test('opens the licences', async () => {
  render(<SettingsPage state={sample()} />);
  expect(screen.getByRole('heading', { name: 'Toneflip 1.0.0' })).toBeDefined();
  await userEvent.click(screen.getByRole('button', { name: 'Licences' }));
  expect(tauri.calls).toEqual([['open', { target: 'licences', file: undefined }]]);
});

test('links the source code once it is public', () => {
  const { rerender } = render(<About version="1.0.0" repository="" />);
  expect(screen.queryByText('Source code')).toBeNull();
  rerender(<About version="1.0.0" repository="https://example.com/toneflip" />);
  expect(screen.getByRole<HTMLAnchorElement>('link', { name: 'Source code' }).href).toBe(
    'https://example.com/toneflip',
  );
});
