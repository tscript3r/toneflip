import { render, screen } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { expect, test, vi } from 'vitest';
import { RadioRow } from './RadioRow';

const row = (checked: boolean, onChoose = vi.fn()) => (
  <RadioRow size="small" group="games" checked={checked} onChoose={onChoose}>
    Tarkov
  </RadioRow>
);

test('is chosen by a click anywhere on the row', async () => {
  const onChoose = vi.fn();
  render(row(false, onChoose));
  expect(screen.getByRole<HTMLInputElement>('radio', { name: 'Tarkov' }).checked).toBe(false);
  await userEvent.click(screen.getByText('Tarkov'));
  expect(onChoose).toHaveBeenCalledOnce();
});

test('scrolls into view once it is the chosen one', () => {
  const scroll = vi.spyOn(Element.prototype, 'scrollIntoView').mockClear();
  const { rerender } = render(row(false));
  expect(scroll).not.toHaveBeenCalled();
  rerender(row(true));
  expect(scroll).toHaveBeenCalledExactlyOnceWith({ block: 'nearest' });
});
