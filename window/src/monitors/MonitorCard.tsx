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

export function MonitorCard({ monitor, onOpenDesktop }: { monitor: Monitor; onOpenDesktop: () => void }) {
  const { model, number, name, shortName, note, full, allowed, settings } = monitor;
  const canChange = settings.length > 0;
  const support = full ? 'Full support' : 'Standard settings';
  return (
    <Card className={css.card}>
      <div className={css.drawing}>
        <MonitorDrawing number={number} width={full ? 150 : 132} />
      </div>
      <div className={css.words}>
        <div className={css.heading}>
          <h2>{name}</h2>
          <span className={css.badge} data-full={full}>
            {canChange ? support : 'Does not answer'}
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
              <MonitorRow title="When no added program is visible">
                <Button kind="text" onClick={onOpenDesktop}>
                  Desktop profile
                </Button>
              </MonitorRow>
            )}
            {(full || allowed) && <ConnectionRow monitor={monitor} />}
            {!full && <ReportRow monitor={monitor} />}
          </>
        )}
      </div>
    </Card>
  );
}
