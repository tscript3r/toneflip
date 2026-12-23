import { send } from '../bridge';
import { Choice } from '../parts/Choice';
import type { ProfileId, Trigger } from '../protocol';
import css from './WhenOn.module.css';

const OPTIONS: { value: Trigger; name: string }[] = [
  { value: 'visible', name: 'Its window is visible' },
  { value: 'running', name: 'The program runs' },
];

/** What keeps a game's profile on. */
export function WhenOn({ profile, trigger }: { profile: ProfileId; trigger: Trigger }) {
  return (
    <div className={css.line}>
      <span aria-hidden="true">On while</span>
      <Choice
        label="On while"
        shape="roomy"
        options={OPTIONS}
        chosen={trigger}
        onChoose={(trigger) => send({ type: 'trigger', profile, trigger })}
      />
    </div>
  );
}
