import { render, screen } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { expect, test } from 'vitest';
import { model } from '../test/sample';
import { fakeTauri } from '../test/tauri';
import { ShareRow } from './ShareRow';

test('says where the test is saved, and opens the folder', async () => {
  const tauri = fakeTauri();
  render(<ShareRow model={model('AUS0001')} />);
  expect(screen.getByText(/^Your test is saved as AUS0001\.toml in the folder monitors\./)).toBeDefined();
  await userEvent.click(screen.getByRole('button', { name: 'Open folder' }));
  expect(tauri.calls).toEqual([['open', { target: 'folder' }]]);
});
