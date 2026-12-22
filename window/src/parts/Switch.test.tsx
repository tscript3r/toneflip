import { render, screen } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { expect, test, vi } from 'vitest';
import { Switch } from './Switch';

test('turns on and off', async () => {
  const onChange = vi.fn();
  const { rerender } = render(<Switch label="News" on={false} onChange={onChange} />);
  const control = screen.getByRole<HTMLInputElement>('switch', { name: 'News' });
  expect(control.checked).toBe(false);
  await userEvent.click(control);
  rerender(<Switch label="News" on onChange={onChange} />);
  expect(control.checked).toBe(true);
  await userEvent.keyboard(' ');
  expect(onChange.mock.calls).toEqual([[true], [false]]);
});

test('shows its label only where nothing else does', () => {
  const { rerender } = render(<Switch label="News" on onChange={vi.fn()} />);
  expect(screen.queryByText('News')).toBeNull();
  rerender(<Switch label="News" labelled on onChange={vi.fn()} />);
  expect(screen.getByText('News')).toBeDefined();
});
