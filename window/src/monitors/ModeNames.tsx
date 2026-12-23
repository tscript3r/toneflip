import { useState } from 'react';
import { send } from '../bridge';
import { Button } from '../parts/Button';
import { TextField } from '../parts/TextField';
import type { ModeName } from '../protocol';
import css from './ModeNames.module.css';

/** Lets the user compare the names of the picture modes with the monitor's own menu. */
export function ModeNames({ modes }: { modes: ModeName[] }) {
  const [names, setNames] = useState(() => modes.map(({ name }) => name));
  return (
    <div className={css.names}>
      <h3>Check the names of the picture modes</h3>
      <p role="status">
        Select Show, open the monitor’s own menu and compare. Correct a name if the menu has another one.
      </p>
      <ul>
        {modes.map(({ level }, at) => (
          <li key={level}>
            <TextField
              aria-label={`Name of picture mode ${at + 1}`}
              maxLength={30}
              value={names[at]}
              onChange={({ target }) => setNames(names.with(at, target.value))}
            />
            <Button aria-label={`Show picture mode ${at + 1}`} onClick={() => send({ type: 'show-mode', level })}>
              Show
            </Button>
          </li>
        ))}
      </ul>
      <div className={css.buttons}>
        <Button
          kind="main"
          disabled={names.some((name) => !name.trim())}
          onClick={() => send({ type: 'name-modes', names })}
        >
          Save
        </Button>
        <Button onClick={() => send({ type: 'stop-test' })}>Discard</Button>
      </div>
    </div>
  );
}
