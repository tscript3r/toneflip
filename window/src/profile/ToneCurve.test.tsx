import { render, screen } from '@testing-library/react';
import { expect, test } from 'vitest';
import { ToneCurve } from './ToneCurve';

test('draws 28 bars, as high and as bright as their greys come out', () => {
  render(<ToneCurve tone={(grey) => grey / 2} />);
  const bars = [...screen.getByRole('img', { name: /^Tone curve of this profile/ }).querySelectorAll('div')];
  expect(bars).toHaveLength(28);
  expect(bars.map((bar) => bar.style.height).slice(0, 2)).toEqual(['0.9%', '2.7%']);
  expect(bars.at(-1)?.style.cssText).toBe('height: 49.1%; background: rgb(125, 125, 125);');
});
