import { send } from '../bridge';
import { Button } from '../parts/Button';
import { Problems } from '../problems/Problems';
import type { State } from '../protocol';
import { MonitorCard } from './MonitorCard';
import css from './MonitorsPage.module.css';
import { isTesting } from './testing';

export function MonitorsPage({ state, onOpenDesktop }: { state: State; onOpenDesktop: () => void }) {
  const testing = state.monitors.some(isTesting);
  return (
    <>
      <Problems problems={state.problems} place="page" />
      <header className={css.header}>
        <div className={css.words}>
          <h1>Monitors</h1>
          <p>A profile changes the monitor that its program is on.</p>
        </div>
        <Button disabled={testing} onClick={() => send({ type: 'look-again' })}>
          Look again
        </Button>
      </header>
      <div className={css.monitors}>
        {state.monitors.map((monitor) => (
          <MonitorCard key={monitor.screen} monitor={monitor} testing={testing} onOpenDesktop={onOpenDesktop} />
        ))}
      </div>
    </>
  );
}
