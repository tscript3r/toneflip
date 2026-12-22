import { render, screen, waitFor } from '@testing-library/react';
import { expect, test, vi } from 'vitest';
import { App } from './App';

const invoke = vi.hoisted(() => vi.fn());
vi.mock('@tauri-apps/api/core', () => ({ invoke }));

test('tells the tray program when the page is on the screen', async () => {
  render(<App />);
  expect(screen.getByRole('heading', { name: 'Toneflip' })).toBeDefined();
  await waitFor(() => expect(invoke).toHaveBeenCalledWith('send', { message: '{"type":"ready"}' }));
});
