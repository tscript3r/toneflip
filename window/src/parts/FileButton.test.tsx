import { fireEvent, render, screen } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { expect, test, vi } from 'vitest';
import { FileButton } from './FileButton';

test('gives the name of the file and never opens it', async () => {
  const onChoose = vi.fn();
  render(
    <FileButton accept=".exe" onChoose={onChoose}>
      Browse
    </FileButton>,
  );
  const input = screen.getByLabelText<HTMLInputElement>('Browse');
  expect(input.accept).toBe('.exe');
  const file = new File(['MZ'], 'rust.exe');
  const reads = [vi.spyOn(file, 'arrayBuffer'), vi.spyOn(file, 'text'), vi.spyOn(FileReader.prototype, 'readAsText')];
  await userEvent.upload(input, file);
  expect(onChoose.mock.calls).toEqual([['rust.exe']]);

  // The same file once more.
  await userEvent.upload(input, file);
  expect(onChoose.mock.calls).toEqual([['rust.exe'], ['rust.exe']]);
  for (const read of reads) expect(read).not.toHaveBeenCalled();
});

test('changes nothing without a file', () => {
  const onChoose = vi.fn();
  render(
    <FileButton accept=".exe" onChoose={onChoose}>
      Browse
    </FileButton>,
  );
  fireEvent.change(screen.getByLabelText('Browse'));
  expect(onChoose).not.toHaveBeenCalled();
});
