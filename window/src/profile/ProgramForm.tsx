import { type FormEvent, useEffect, useId, useState } from 'react';
import { useOpenPrograms } from '../add/useOpenPrograms';
import { send } from '../bridge';
import { Button } from '../parts/Button';
import { FileButton } from '../parts/FileButton';
import { TextField } from '../parts/TextField';
import { isSame } from '../programs';
import type { Profile, ProgramName, State } from '../protocol';
import { takeFocus } from '../takeFocus';
import { useWaiting } from '../useWaiting';
import css from './ProgramForm.module.css';

interface Props {
  state: State;
  profile: Profile;
  /** The program that gets another file name. Without it, the form adds one. */
  program?: ProgramName;
  onClose: () => void;
}

export function ProgramForm({ state, profile, program, onClose }: Props) {
  const [name, setName] = useState<string>(program ?? '');
  const [sent, setSent] = useState<string>();
  // Until the answer is here, the state can still have an older error.
  const [waiting, wait] = useWaiting(state, 0, 500);
  const [field, open] = [useId(), useId()];
  useOpenPrograms();

  const has = (file: string) => profile.programs.some((one) => isSame(one, file));
  // The new name can also belong to another program of this profile. Then the old one is still there.
  const isDone = sent !== undefined && has(sent) && (!program || isSame(program, sent) || !has(program));
  useEffect(() => {
    if (isDone) onClose();
  }, [isDone, onClose]);

  const save = (event: FormEvent) => {
    event.preventDefault();
    if (program) send({ type: 'change-program', program, to: name });
    // A program for a profile that is already there gets no starting look.
    else send({ type: 'add', name: profile.name, program: name, look: '' });
    setSent(name.trim());
    wait();
  };

  return (
    <form className={css.form} onSubmit={save}>
      <label htmlFor={field}>{program ? 'File name of the program' : 'Add another program'}</label>
      <p>Pick one that is open, or enter its file name.</p>
      <div className={css.line}>
        <TextField
          id={field}
          ref={takeFocus}
          list={open}
          placeholder="program.exe"
          value={name}
          onChange={({ target }) => setName(target.value)}
        />
        <datalist id={open}>
          {state.programs.map(({ program, title }) => (
            <option key={program} value={program}>
              {title}
            </option>
          ))}
        </datalist>
        <FileButton accept=".exe" onChoose={setName}>
          Browse
        </FileButton>
      </div>
      {sent !== undefined && !waiting && state.error && (
        <p className={css.error} role="alert">
          {state.error}
        </p>
      )}
      <div className={css.line}>
        <Button kind="main" type="submit" disabled={!name.trim()}>
          {program ? 'Save' : 'Add'}
        </Button>
        <Button onClick={onClose}>Cancel</Button>
      </div>
    </form>
  );
}
