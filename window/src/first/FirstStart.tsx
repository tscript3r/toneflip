import { send } from '../bridge';
import { Button } from '../parts/Button';
import { Switch } from '../parts/Switch';
import { Problems } from '../problems/Problems';
import type { State } from '../protocol';
import css from './FirstStart.module.css';
import { headline } from './headline';
import { Logo } from './Logo';
import { ReadyMonitor } from './ReadyMonitor';

export function FirstStart({ state, onAddGame }: { state: State; onAddGame: () => void }) {
  const { monitors, problems, autostart } = state;
  const { title, text } = headline(monitors);
  const later = () => send({ type: 'welcomed' });
  const addGame = () => {
    later();
    onAddGame();
  };
  return (
    <main className={css.page}>
      <Logo />
      <div className={css.column}>
        <h1>{title}</h1>
        <p className={css.text}>{text}</p>
        <Problems problems={problems} place="column" />
        <ul className={css.monitors}>
          {monitors.map((monitor) => (
            <ReadyMonitor key={monitor.screen} monitor={monitor} />
          ))}
        </ul>
        <div className={css.row}>
          <div className={css.words}>
            <div className={css.title}>Start with Windows</div>
            <p>Starts in the tray. No window opens.</p>
          </div>
          <Switch label="Start with Windows" on={autostart} onChange={(on) => send({ type: 'autostart', on })} />
        </div>
        <div className={css.buttons}>
          <Button kind="main" onClick={addGame}>
            Add your first program
          </Button>
          <Button onClick={later}>Later</Button>
        </div>
      </div>
    </main>
  );
}
