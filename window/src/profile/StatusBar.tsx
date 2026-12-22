import { send } from '../bridge';
import { Switch } from '../parts/Switch';
import type { State } from '../protocol';
import css from './StatusBar.module.css';
import { statusOf } from './status';

export function StatusBar({ state }: { state: State }) {
  const { title, text } = statusOf(state);
  return (
    <div className={css.bar}>
      <span className={css.title}>{title}</span>
      <span className={css.text}>{text}</span>
      <Switch
        label="Switch automatically"
        labelled
        on={state.automatic}
        onChange={(on) => send({ type: 'automatic', on })}
      />
    </div>
  );
}
