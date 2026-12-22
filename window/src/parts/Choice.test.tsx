import { render, screen } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { expect, test, vi } from 'vitest';
import { Choice } from './Choice';

const options = [
  { value: 0, name: 'Off' },
  { value: 1, name: 'Low' },
  { value: 2, name: 'High' },
];

function show(props: { chosen?: number; given?: boolean; disabled?: boolean }) {
  const onChoose = vi.fn();
  render(<Choice label="Filter" options={options} chosen={undefined} onChoose={onChoose} {...props} />);
  return onChoose;
}

const radio = (name: string) => screen.getByRole<HTMLInputElement>('radio', { name });

test('is a group of radio buttons with a name', async () => {
  const onChoose = show({ chosen: 1 });
  expect(screen.getByRole('radiogroup', { name: 'Filter' })).toBeDefined();
  expect(options.map(({ name }) => radio(name).checked)).toEqual([false, true, false]);
  await userEvent.click(radio('High'));
  expect(onChoose.mock.calls).toEqual([[2]]);
});

test('can be changed with the arrow keys', async () => {
  const onChoose = show({ chosen: 1 });
  await userEvent.tab();
  await userEvent.keyboard('{ArrowRight}');
  expect(onChoose.mock.calls).toEqual([[2]]);
});

test('selects nothing for a value that is not among the options', () => {
  show({ chosen: 7 });
  expect(screen.queryByRole('radio', { checked: true })).toBeNull();
});

test('lets the user choose what is only given', async () => {
  const onChoose = show({ chosen: 1, given: true });
  await userEvent.click(radio('Low'));
  expect(onChoose.mock.calls).toEqual([[1]]);
});

test('does not send again what is already chosen', async () => {
  const onChoose = show({ chosen: 1 });
  await userEvent.click(radio('Low'));
  expect(onChoose).not.toHaveBeenCalled();
});

test('can’t be used while disabled', async () => {
  const onChoose = show({ chosen: 1, given: true, disabled: true });
  await userEvent.click(radio('Low'));
  await userEvent.click(radio('High'));
  expect(onChoose).not.toHaveBeenCalled();
});
