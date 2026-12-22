import { act, screen } from '@testing-library/react';
import { expect, test } from 'vitest';
import { sample } from './test/sample';
import { fakeTauri } from './test/tauri';

test('puts the app on the page', async () => {
  const { tell } = fakeTauri();
  document.body.innerHTML = '<div id="root"></div>';
  await act(() => import('./main'));
  await tell(sample());
  expect(screen.getByRole('heading', { level: 1 }).textContent).toBe('Desktop');
});
