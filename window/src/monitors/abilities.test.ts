import { expect, test } from 'vitest';
import { id, level, monitorsOf, sample } from '../test/sample';
import { abilities } from './abilities';

const [asus, lenovo] = monitorsOf(sample());

test('names the best-known settings first', () => {
  expect(abilities(asus)).toEqual([
    'Picture mode',
    'Brightness',
    'Contrast',
    'Saturation',
    'VividPixel',
    'Gamma',
    'Temperature',
    'Red, green, blue',
    'Shadow Boost',
    'Blue light filter',
    'Overdrive',
  ]);
  expect(abilities(lenovo)).toEqual(['Brightness', 'Contrast', 'Temperature', 'Red, green, blue']);
});

test('puts settings that it does not know at the end, in the monitor’s order', () => {
  const slider = { highest: level(10) };
  const settings = [
    { id: id('sharpness'), name: 'Sharpness', slider },
    { id: id('black-level'), name: 'Black level', slider },
    ...lenovo.settings,
  ];
  expect(abilities({ ...lenovo, settings }).slice(-2)).toEqual(['Sharpness', 'Black level']);
});
