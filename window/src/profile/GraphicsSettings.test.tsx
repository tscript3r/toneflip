import { fireEvent, render, screen } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { beforeEach, expect, test } from 'vitest';
import type { Graphics, Monitor } from '../protocol';
import { monitorsOf, sample, TARKOV } from '../test/sample';
import { fakeTauri } from '../test/tauri';
import { NEUTRAL } from '../view';
import { GraphicsSettings } from './GraphicsSettings';

const [asus] = monitorsOf(sample());
let tauri: ReturnType<typeof fakeTauri>;

beforeEach(() => {
  tauri = fakeTauri();
});

const card = (graphics: Partial<Graphics>, monitor: Monitor = asus) => (
  <GraphicsSettings profile={TARKOV} monitor={monitor} graphics={{ ...NEUTRAL, ...graphics }} />
);
const command = (graphics: Partial<Graphics>) => ({
  type: 'graphics',
  profile: TARKOV,
  model: asus.model,
  graphics: { ...NEUTRAL, ...graphics },
});
const slider = (name: string) => screen.getByRole<HTMLInputElement>('slider', { name: `Graphics card ${name}` });
const sliders = () =>
  screen.queryAllByRole('slider').map((one) => [one.getAttribute('aria-label'), one.getAttribute('aria-valuetext')]);

test('shows only the switch while it is off', async () => {
  render(card({}));
  expect(screen.getByText('Neutral. Turn on for vibrance, hue and extra gamma.')).toBeDefined();
  expect(sliders()).toEqual([]);
  await userEvent.click(screen.getByRole('switch', { name: 'Also adjust the graphics card' }));
  expect(tauri.sent).toEqual([command({ on: true })]);
  expect(screen.getByText('These come on top of the monitor settings.')).toBeDefined();
});

test('shows every value with its unit', () => {
  render(card({ on: true, vibrance: 62, hue: 5, brightness: 45, contrast: 55, gamma: 1.2 }));
  expect(sliders()).toEqual([
    ['Graphics card vibrance', '62%'],
    ['Graphics card hue', '5°'],
    ['Graphics card brightness', '45%'],
    ['Graphics card contrast', '55%'],
    ['Graphics card gamma', '1.20'],
  ]);
});

test('hides vibrance and hue where the graphics card has none', () => {
  const { rerender } = render(card({ on: true }, { ...asus, vibrance: false }));
  expect(sliders()[0]).toEqual(['Graphics card hue', '0°']);
  rerender(card({ on: true }, { ...asus, vibrance: false, hue: false }));
  expect(sliders()[0]).toEqual(['Graphics card brightness', '50%']);
});

test('lights up what is not neutral', () => {
  render(card({ on: true, vibrance: 62, gamma: 1.2 }));
  const lit = screen.getAllByRole('slider').map((one) => one.parentElement?.dataset.lit);
  expect(lit).toEqual(['true', 'false', 'false', 'false', 'true']);
});

test('sends all values together, so two quick changes both stay', () => {
  render(card({ on: true }));
  fireEvent.change(slider('vibrance'), { target: { value: 75 } });
  fireEvent.change(slider('gamma'), { target: { value: 1.15 } });
  expect(tauri.sent).toEqual([command({ on: true, vibrance: 75 }), command({ on: true, vibrance: 75, gamma: 1.15 })]);
  expect(slider('vibrance').value).toBe('75');
  expect(slider('gamma').getAttribute('aria-valuetext')).toBe('1.15');
});
