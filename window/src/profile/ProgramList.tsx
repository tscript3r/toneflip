import { type MouseEvent, useState } from 'react';
import type { Profile, ProgramName, State } from '../protocol';
import css from './ProgramList.module.css';
import { ProgramMenu } from './ProgramMenu';

/** The programs of a profile. A click on one opens its menu, and the plus adds another. */
export function ProgramList({ state, profile }: { state: State; profile: Profile }) {
  const [opened, setOpened] = useState<{ click: number; program?: ProgramName; left: number; top: number }>();
  const open = (event: MouseEvent, program?: ProgramName) => {
    event.preventDefault();
    const { left, bottom } = event.currentTarget.getBoundingClientRect();
    setOpened({ click: event.timeStamp, program, left, top: bottom + 6 });
  };
  return (
    <>
      <ul className={css.programs}>
        {profile.programs.map((program) => (
          <li key={program}>
            <button
              type="button"
              className={css.program}
              aria-haspopup="menu"
              onClick={(event) => open(event, program)}
              onContextMenu={(event) => open(event, program)}
            >
              {program}
            </button>
          </li>
        ))}
        <li>
          <button
            type="button"
            className={css.plus}
            aria-label="Add another program"
            title="Add another program"
            onClick={(event) => open(event)}
          >
            +
          </button>
        </li>
      </ul>
      {/* With a key, every click gets a new one, which opens at its place. */}
      {opened && <ProgramMenu key={opened.click} state={state} profile={profile} {...opened} />}
    </>
  );
}
