import { render, screen } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { expect, test, vi } from 'vitest';
import { TARKOV } from '../test/sample';
import { fakeTauri } from '../test/tauri';
import { RemoveGame } from './RemoveGame';

const button = (name: string) => screen.getByRole('button', { name });
const QUESTION = 'Remove Escape from Tarkov and its settings?';

test('asks first', async () => {
  const { sent } = fakeTauri();
  const onRemoved = vi.fn();
  render(<RemoveGame game={TARKOV} onRemoved={onRemoved} />);
  await userEvent.click(button('Remove this profile'));
  expect(screen.getByText(QUESTION)).toBeDefined();
  expect(sent).toEqual([]);
  await userEvent.click(button('Remove'));
  expect(sent).toEqual([{ type: 'remove', profile: TARKOV }]);
  expect(onRemoved).toHaveBeenCalledOnce();
});

test('keeps the game, and the keyboard’s place on the page', async () => {
  const { sent } = fakeTauri();
  render(<RemoveGame game={TARKOV} onRemoved={vi.fn()} />);
  expect(document.activeElement).toBe(document.body);
  await userEvent.click(button('Remove this profile'));
  expect(document.activeElement).toBe(button('Keep'));
  await userEvent.keyboard('{Enter}');
  expect(document.activeElement).toBe(button('Remove this profile'));
  expect(screen.queryByText(QUESTION)).toBeNull();
  expect(sent).toEqual([]);
});
