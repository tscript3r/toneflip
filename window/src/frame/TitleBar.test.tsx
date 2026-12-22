import { render, screen } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { expect, test } from 'vitest';
import { fakeTauri } from '../test/tauri';
import { TitleBar } from './TitleBar';

test('moves, minimises, maximises and closes the window', async () => {
  const { calls } = fakeTauri();
  render(<TitleBar />);
  expect(screen.getByRole('banner').dataset.tauriDragRegion).toBe('deep');
  for (const name of ['Minimise', 'Maximise', 'Close to tray'])
    await userEvent.click(screen.getByRole('button', { name }));
  expect(calls.map(([name]) => name)).toEqual([
    'plugin:window|minimize',
    'plugin:window|toggle_maximize',
    'plugin:window|close',
  ]);
});

test('shows the logo in the colours of the app icon', () => {
  render(<TitleBar />);
  expect(screen.getByRole('banner').querySelector('path')?.getAttribute('fill')).toMatch(/^url/);
});
