import { send } from '../bridge';
import { Card } from '../parts/Card';
import { Slider } from '../parts/Slider';
import { Switch } from '../parts/Switch';
import { useDraft } from '../parts/useDraft';
import type { Graphics, Monitor, ProfileId } from '../protocol';
import { NEUTRAL } from '../view';
import css from './GraphicsSettings.module.css';

const percent = (value: number) => `${value}%`;

const ROWS = [
  { id: 'vibrance', name: 'Vibrance', lowest: 50, highest: 100, step: 1, text: percent },
  { id: 'hue', name: 'Hue', lowest: 0, highest: 359, step: 1, text: (value: number) => `${value}°` },
  { id: 'brightness', name: 'Brightness', lowest: 0, highest: 100, step: 1, text: percent },
  { id: 'contrast', name: 'Contrast', lowest: 0, highest: 100, step: 1, text: percent },
  { id: 'gamma', name: 'Gamma', lowest: 0.3, highest: 2.8, step: 0.01, text: (value: number) => value.toFixed(2) },
] as const;

interface Props {
  profile: ProfileId;
  monitor: Monitor;
  graphics: Graphics;
}

export function GraphicsSettings({ profile, monitor, graphics }: Props) {
  const { model, vibrance, hue } = monitor;
  // All values travel together, so the draft is all of them: a second slider must not send back the first one's old value.
  const [draft, change] = useDraft(graphics, (graphics) => send({ type: 'graphics', profile, model, graphics }));
  const canChange = { vibrance, hue, brightness: true, contrast: true, gamma: true };
  return (
    <Card className={css.card}>
      <div className={css.heading}>
        <div className={css.words}>
          <h2>Graphics card</h2>
          <p>
            {draft.on
              ? 'These come on top of the monitor settings.'
              : 'Neutral. Turn on for vibrance, hue and extra gamma.'}
          </p>
        </div>
        <Switch label="Also adjust the graphics card" on={draft.on} onChange={(on) => change({ ...draft, on })} />
      </div>
      {draft.on &&
        ROWS.filter(({ id }) => canChange[id]).map(({ id, name, text, ...range }) => (
          <div key={id} className={css.row}>
            <span className={css.name}>{name}</span>
            <Slider
              label={`Graphics card ${name.toLowerCase()}`}
              value={draft[id]}
              text={text(draft[id])}
              lit={draft[id] !== NEUTRAL[id]}
              onChange={(value) => change({ ...draft, [id]: value })}
              {...range}
            />
            <span className={css.value} aria-hidden="true">
              {text(draft[id])}
            </span>
          </div>
        ))}
    </Card>
  );
}
