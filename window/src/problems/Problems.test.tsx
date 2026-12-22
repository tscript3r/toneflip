import { render, screen, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { expect, test } from 'vitest';
import type { Problem } from '../protocol';
import { fakeTauri } from '../test/tauri';
import { Problems } from './Problems';

test('takes no room without a problem', () => {
  const { container } = render(<Problems problems={[]} place="page" />);
  expect(container.innerHTML).toBe('');
});

test('shows a card with a button for every problem, and only one when two equal monitors have the same', async () => {
  const { sent, calls } = fakeTauri();
  const silent: Problem = { type: 'silent', monitor: 'XG27ACMG' };
  const hdr: Problem = { type: 'hdr', monitor: 'XG27ACMG' };
  render(<Problems problems={[silent, hdr, hdr]} place="page" />);
  const titles = screen.getAllByRole('heading').map(({ textContent }) => textContent);
  expect(titles).toEqual(['The XG27ACMG does not answer', 'HDR is on']);

  const card = screen.getByRole('heading', { name: 'The XG27ACMG does not answer' }).closest('section') as HTMLElement;
  await userEvent.click(within(card).getByRole('button', { name: 'Try again' }));
  expect(sent).toEqual([{ type: 'look-again' }]);
  expect(calls).toEqual([]);
});
