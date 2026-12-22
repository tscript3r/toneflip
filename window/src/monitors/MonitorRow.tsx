import type { ReactNode } from 'react';
import css from './MonitorRow.module.css';

interface Props {
  title: string;
  /** More about it, in paragraphs. */
  notes?: ReactNode;
  children: ReactNode;
}

export function MonitorRow({ title, notes, children }: Props) {
  return (
    <div className={css.row}>
      <div className={css.words}>
        <div className={css.title}>{title}</div>
        {notes && <div className={css.notes}>{notes}</div>}
      </div>
      {children}
    </div>
  );
}
