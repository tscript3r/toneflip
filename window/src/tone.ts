// The tone curve: how bright a grey comes out, from 0 (black) to 1 (white).
import type { Graphics } from './protocol';
import { choiceAt, type View } from './view';

export type Tone = (grey: number) => number;

const clamp = (value: number) => Math.min(1, Math.max(0, value));

/** The graphics card comes first, then the monitor. */
export function toneOf({ settings, graphics }: View): Tone {
  let gamma = 2.2;
  let lift = 0;
  let steepness = 1;
  for (const { setting, level } of settings) {
    const choice = choiceAt(setting, level);
    gamma = choice?.gamma ?? gamma;
    lift = choice?.lift ?? lift;
    if ('slider' in setting && setting.slider.neutral !== undefined && level !== undefined)
      steepness = 1 + (level - setting.slider.neutral) / 200;
  }
  return (grey) => {
    const sent = graphics.on ? cardTone(graphics, grey) : grey;
    const lifted = sent ** (gamma / 2.2) + 0.37 * lift * sent * (1 - sent) ** 3;
    return clamp((lifted - 0.5) * steepness + 0.5);
  };
}

/** The formula from the driver's ramp, on whose scale 0 to 100 % are 80 to 120 and 100 is neutral. */
function cardTone({ brightness, contrast, gamma }: Graphics, grey: number): number {
  const shift = (percent: number) => (80 + 0.4 * percent - 100) / 100;
  const k = shift(contrast);
  const x = grey - 0.5;
  const steep = k <= 0 ? (k + 1) * x : x / (1 - k);
  return clamp(shift(brightness) + steep + 0.5) ** (1 / gamma);
}

/** The area under the curve as an SVG path, 36 wide and 36 high. */
export function area(tone: Tone): string {
  const points = Array.from({ length: 13 }, (_, i) => `L${i * 3} ${(36 - 36 * tone(i / 12)).toFixed(1)}`);
  return `M0 36 ${points.join(' ')} L36 36 Z`;
}
