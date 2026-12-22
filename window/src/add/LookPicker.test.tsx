import { render, screen } from '@testing-library/react';
import { expect, test, vi } from 'vitest';
import { monitorsOf, sample } from '../test/sample';
import { DRAWINGS } from './drawings';
import { LookPicker } from './LookPicker';

test('draws the four known looks by hand, and any other from its levels', () => {
  const [asus] = monitorsOf(sample());
  const [neutral, ...others] = asus.looks;
  if (!neutral) throw new Error('The sample has no looks.');
  const monitor = { ...asus, looks: [{ ...neutral, name: 'Flat' }, ...others] };
  render(<LookPicker monitor={monitor} chosen="Flat" onChoose={vi.fn()} />);
  const curves = screen.getAllByRole('radio').map((radio) => radio.parentElement?.querySelector('path'));
  expect(curves.map((curve) => curve?.getAttribute('d'))).toEqual([
    'M0 36 L0 36.0 L3 33.0 L6 30.0 L9 27.0 L12 24.0 L15 21.0 L18 18.0 L21 15.0 L24 12.0 L27 9.0 L30 6.0 L33 3.0 L36 0.0 L36 36 Z',
    DRAWINGS['Brighter shadows'],
    DRAWINGS['Deeper blacks'],
    DRAWINGS['More contrast'],
  ]);
  expect(curves.map((curve) => curve?.getAttribute('fill'))).toEqual(['#FFFFFF', '#A6A6A6', '#A6A6A6', '#A6A6A6']);
});
