import { MonitorDrawing } from '../parts/MonitorDrawing';
import { WarningSign } from '../parts/WarningSign';
import type { Monitor } from '../protocol';
import css from './FirstStart.module.css';

export function ReadyMonitor({ monitor }: { monitor: Monitor }) {
  const { number, name, full, answers } = monitor;
  const support = full ? 'Full support' : 'Standard settings';
  return (
    <li className={css.row}>
      <MonitorDrawing number={number} width={58} />
      <div className={css.words}>
        <div className={css.title}>{name}</div>
        <p>{answers ? support : 'Does not answer'}</p>
      </div>
      {answers ? (
        <svg className={css.ready} width="22" height="22" viewBox="0 0 22 22" role="img" aria-label="Ready">
          <path d="M4 11.5 L9 16.5 L18 6" />
        </svg>
      ) : (
        <WarningSign size={22} />
      )}
    </li>
  );
}
