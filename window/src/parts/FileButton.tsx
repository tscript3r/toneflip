import type { ReactNode } from 'react';
import button from './Button.module.css';
import css from './FileButton.module.css';

interface Props {
  accept: string;
  /** Gets the file's name and nothing else. */
  onChoose: (name: string) => void;
  children: ReactNode;
}

export function FileButton({ accept, onChoose, children }: Props) {
  return (
    <label className={`${button.plain} ${css.button}`}>
      {children}
      <input
        type="file"
        accept={accept}
        onChange={({ target }) => {
          const file = target.files?.[0];
          if (file) onChoose(file.name);
          // Otherwise the same file can't be chosen again.
          target.value = '';
        }}
      />
    </label>
  );
}
