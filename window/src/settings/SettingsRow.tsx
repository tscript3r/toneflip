import type { ReactNode } from 'react';
import css from './SettingsRow.module.css';

export function SettingsRow({ title, note, children }: { title: string; note: string; children: ReactNode }) {
  return (
    <div className={css.row}>
      <div className={css.words}>
        <div className={css.title}>{title}</div>
        <p>{note}</p>
      </div>
      {children}
    </div>
  );
}
