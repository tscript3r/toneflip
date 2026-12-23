import { useState } from 'react';
import { send } from '../bridge';
import { Menu } from '../parts/Menu';
import { Popup } from '../parts/Popup';
import type { Profile, ProgramName, State } from '../protocol';
import { ProgramForm } from './ProgramForm';

/** The form with its frame and some distance to the edge of the window. */
const FORM_WIDTH = 364;

interface Props {
  state: State;
  profile: Profile;
  /** The program that was clicked. Without it, the user adds one. */
  program?: ProgramName;
  left: number;
  top: number;
}

export function ProgramMenu({ state, profile, program, left, top }: Props) {
  const [editing, setEditing] = useState(false);
  const isForm = editing || !program;
  return (
    <Popup left={isForm ? Math.min(left, window.innerWidth - FORM_WIDTH) : left} top={top}>
      {(close) => {
        if (isForm) return <ProgramForm state={state} profile={profile} program={program} onClose={close} />;
        const remove = () => {
          send({ type: 'change-program', program, to: null });
          close();
        };
        // Without any program, the profile would never be on again.
        const last = profile.programs.length === 1;
        const items = [{ name: 'Edit', onChoose: () => setEditing(true) }];
        return <Menu label={program} items={last ? items : [...items, { name: 'Delete', onChoose: remove }]} />;
      }}
    </Popup>
  );
}
