import { fireEvent, render, screen } from '@testing-library/react';
import { expect, test, vi } from 'vitest';
import { Slider } from './Slider';

const slider = () => screen.getByRole<HTMLInputElement>('slider', { name: 'Gamma' });

test('is a native slider that says its value in words', () => {
  const onChange = vi.fn();
  render(
    <Slider label="Gamma" value={1.8} lowest={0.3} highest={2.8} step={0.01} text="1.80" lit onChange={onChange} />,
  );
  expect(slider().value).toBe('1.8');
  expect(slider().getAttribute('aria-valuetext')).toBe('1.80');
  fireEvent.change(slider(), { target: { value: '1.85' } });
  expect(onChange).toHaveBeenCalledExactlyOnceWith(1.85);
});

test('draws the line up to the value, and the thumb there', () => {
  const { container } = render(
    <Slider label="Gamma" value={75} lowest={50} highest={100} text="75%" lit={false} onChange={vi.fn()} />,
  );
  expect([...container.querySelectorAll('[style]')].map((part) => part.getAttribute('style'))).toEqual([
    'width: 50%;',
    'left: 50%;',
  ]);
});

test('stands in the middle while its value is not known', () => {
  render(<Slider label="Gamma" value={null} highest={100} text="Unknown" lit={false} onChange={vi.fn()} />);
  expect(slider().value).toBe('50');
  expect(slider().getAttribute('aria-valuetext')).toBe('Unknown');
});
