import { useId } from 'react';
import { Card } from '../parts/Card';
import { FileButton } from '../parts/FileButton';
import { RadioRow } from '../parts/RadioRow';
import { TextField } from '../parts/TextField';
import type { Program, ProgramName } from '../protocol';
import css from './ProgramPicker.module.css';

interface Props {
  programs: Program[];
  picked: ProgramName | undefined;
  onPick: (program: Program) => void;
  /** The file name of a program that is not in the list. */
  file: string;
  onFile: (file: string) => void;
}

export function ProgramPicker({ programs, picked, onPick, file, onFile }: Props) {
  const group = useId();
  const field = useId();
  return (
    <Card className={css.card}>
      <h2>Open programs</h2>
      <p className={css.hint}>Start the program first, then pick it here.</p>
      <div className={css.programs} role="radiogroup" aria-label="Open programs">
        {programs.map((one) => (
          <RadioRow
            key={one.program}
            size="large"
            group={group}
            checked={one.program === picked}
            onChoose={() => onPick(one)}
          >
            <span className={css.words}>
              <span className={css.title}>{one.title}</span>
              <span className={css.file}>{one.program}</span>
            </span>
          </RadioRow>
        ))}
      </div>
      <div className={css.other}>
        <label htmlFor={field}>Not in the list?</label>
        <div className={css.fields}>
          <TextField
            id={field}
            className={css.narrow}
            placeholder="program.exe"
            value={file}
            onChange={(event) => onFile(event.target.value)}
          />
          <FileButton accept=".exe" onChoose={onFile}>
            Browse
          </FileButton>
        </div>
      </div>
    </Card>
  );
}
