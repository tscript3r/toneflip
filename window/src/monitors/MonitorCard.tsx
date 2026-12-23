import { send } from '../bridge';
import { Button } from '../parts/Button';
import { Card } from '../parts/Card';
import { MonitorDrawing } from '../parts/MonitorDrawing';
import { Switch } from '../parts/Switch';
import type { Monitor } from '../protocol';
import { abilities } from './abilities';
import { ConnectionRow } from './ConnectionRow';
import css from './MonitorCard.module.css';
import { MonitorRow } from './MonitorRow';
import { ReportRow } from './ReportRow';
import { ShareRow } from './ShareRow';
import { isFull, SUPPORT } from './support';
import { TestRow } from './TestRow';

interface Props {
  monitor: Monitor;
  /** Whether a test runs on any monitor. Asking any of them something else would end it. */
  testing: boolean;
  onOpenDesktop: () => void;
}

export function MonitorCard({ monitor, testing, onOpenDesktop }: Props) {
  const { model, number, name, shortName, note, support, allowed, settings } = monitor;
  const canChange = settings.length > 0;
  const full = isFull(support);
  return (
    <Card className={css.card}>
      <div className={css.drawing}>
        <MonitorDrawing number={number} width={full ? 150 : 132} />
      </div>
      <div className={css.words}>
        <div className={css.heading}>
          <h2>{name}</h2>
          <span className={css.badge} data-full={full}>
            {canChange ? SUPPORT[support] : 'Does not answer'}
          </span>
        </div>
        <p className={css.note}>
          {canChange
            ? note
            : 'This monitor does not take commands from the PC. If its own menu has a DDC/CI setting, turn it on and look again.'}
        </p>
        {canChange && (
          <>
            <ul className={css.abilities}>
              {abilities(monitor).map((ability) => (
                <li key={ability}>{ability}</li>
              ))}
            </ul>
            <MonitorRow title="Profiles may change this monitor">
              <Switch
                label={`Profiles may change the ${shortName}`}
                on={allowed}
                onChange={(on) => send({ type: 'allow', model, on })}
              />
            </MonitorRow>
            {allowed && (
              <MonitorRow title="When no other profile is on">
                <Button kind="text" onClick={onOpenDesktop}>
                  Desktop profile
                </Button>
              </MonitorRow>
            )}
            {support === 'untested' && <TestRow monitor={monitor} testing={testing} />}
            {!testing && (full || allowed) && <ConnectionRow monitor={monitor} />}
            {!testing && !full && <ReportRow monitor={monitor} />}
            {support === 'measured' && <ShareRow model={model} />}
          </>
        )}
      </div>
    </Card>
  );
}
