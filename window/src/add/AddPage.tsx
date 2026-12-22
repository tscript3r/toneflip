import { type FormEvent, useEffect, useId, useState } from 'react';
import { send } from '../bridge';
import { Button } from '../parts/Button';
import { Card } from '../parts/Card';
import { TextField } from '../parts/TextField';
import type { ProfileId, Program, State } from '../protocol';
import { useWaiting } from '../useWaiting';
import css from './AddPage.module.css';
import { LookPicker } from './LookPicker';
import { ProgramPicker } from './ProgramPicker';
import { useOpenPrograms } from './useOpenPrograms';

interface Props {
  state: State;
  onAdded: (game: ProfileId) => void;
  onCancel: () => void;
}

/** The tray program adds a missing ending, and takes upper and lower case as the same. */
const isSame = (one: string, other: string) => full(one) === full(other);
const full = (program: string) => program.toLowerCase().replace(/(\.exe)?$/, '.exe');

export function AddPage({ state, onAdded, onCancel }: Props) {
  const [picked, setPicked] = useState<Program>();
  const [file, setFile] = useState('');
  const [typed, setTyped] = useState<string>();
  const [look, setLook] = useState('Brighter shadows');
  const [sent, setSent] = useState<{ name: string; program: string }>();
  // Until the answer is here, the state can still have an older error.
  const [waiting, wait] = useWaiting(state, 0, 500);
  const nameField = useId();
  useOpenPrograms();

  const { monitors, profiles, programs, error } = state;
  const program = picked?.program ?? file.trim();
  const name = typed ?? picked?.title ?? file.trim().replace(/\.exe$/i, '');
  const monitor =
    monitors.find(({ allowed, looks }) => allowed && looks.length > 0) ??
    monitors.find(({ looks }) => looks.length > 0);
  const added = profiles.find(
    (profile) => profile.name === sent?.name && profile.programs.some((one) => isSame(one, sent.program)),
  );

  useEffect(() => {
    if (added) onAdded(added.name);
  }, [added, onAdded]);

  const choose = (program: Program | undefined, file: string) => {
    setPicked(program);
    setFile(file);
    if (!typed?.trim()) setTyped(undefined);
  };
  const add = (event: FormEvent) => {
    event.preventDefault();
    const game = { name: name.trim(), program };
    send({ type: 'add', ...game, look });
    setSent(game);
    wait();
  };

  return (
    <form onSubmit={add}>
      <header className={css.header}>
        <h1>Add a program</h1>
        <p>Toneflip only compares the program’s name. It never opens the program.</p>
      </header>
      <div className={css.columns}>
        <ProgramPicker
          programs={programs}
          picked={picked?.program}
          onPick={(program) => choose(program, '')}
          file={file}
          onFile={(file) => choose(undefined, file)}
        />
        <Card className={css.card}>
          <h2>Starting look</h2>
          <p className={css.hint}>You can change every setting afterwards.</p>
          {monitor && <LookPicker monitor={monitor} chosen={look} onChoose={setLook} />}
          <label htmlFor={nameField}>Profile name</label>
          <TextField
            id={nameField}
            className={css.name}
            value={name}
            onChange={(event) => setTyped(event.target.value)}
          />
        </Card>
      </div>
      <footer className={css.footer}>
        {sent && !waiting && error && (
          <p className={css.error} role="alert">
            {error}
          </p>
        )}
        <Button onClick={onCancel}>Cancel</Button>
        <Button kind="main" type="submit" disabled={!program || !name.trim()}>
          <span className={css.add}>Add {name}</span>
        </Button>
      </footer>
    </form>
  );
}
