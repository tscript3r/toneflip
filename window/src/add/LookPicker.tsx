import { useId } from 'react';
import { Curve } from '../parts/Curve';
import type { Monitor } from '../protocol';
import { area, toneOf } from '../tone';
import { viewOfLook } from '../view';
import { DRAWINGS } from './drawings';
import css from './LookPicker.module.css';

interface Props {
  monitor: Monitor;
  chosen: string;
  onChoose: (look: string) => void;
}

export function LookPicker({ monitor, chosen, onChoose }: Props) {
  const group = useId();
  return (
    <div className={css.looks} role="radiogroup" aria-label="Starting look">
      {monitor.looks.map((look) => {
        const { name, note } = look;
        return (
          <label key={name} className={css.look}>
            <input type="radio" name={group} checked={name === chosen} onChange={() => onChoose(name)} />
            <Curve
              area={DRAWINGS[name] ?? area(toneOf(viewOfLook(monitor, look)))}
              size="large"
              lit={name === chosen}
            />
            <span>
              <span className={css.name}>{name}</span>
              <span className={css.note}>{note}</span>
            </span>
          </label>
        );
      })}
    </div>
  );
}
