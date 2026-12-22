import { send } from '../bridge';
import { Card } from '../parts/Card';
import { Choice } from '../parts/Choice';
import type { ModelId, Monitor, ProfileId } from '../protocol';
import type { View } from '../view';
import css from './MonitorSettings.module.css';
import { SettingRow } from './SettingRow';

interface Props {
  profile: ProfileId;
  monitor: Monitor;
  /** All that the user can choose from. */
  monitors: Monitor[];
  view: View;
  onChooseModel: (model: ModelId) => void;
}

export function MonitorSettings({ profile, monitor, monitors, view, onChooseModel }: Props) {
  const { model, modes } = monitor;
  const hasModes = modes.length > 0;
  return (
    <Card className={css.card}>
      <div className={css.heading}>
        <h2>Monitor</h2>
        {monitors.length > 1 ? (
          <Choice
            label="Monitor"
            shape="roomy"
            options={monitors.map(({ model, shortName }) => ({ value: model, name: shortName }))}
            chosen={model}
            onChoose={onChooseModel}
          />
        ) : (
          <span className={css.monitor}>{monitor.name}</span>
        )}
      </div>
      {hasModes && (
        <div className={css.modes}>
          <h3>Picture mode</h3>
          <Choice
            label="Picture mode"
            shape="tiles"
            options={modes.map(({ level, name }) => ({ value: level, name }))}
            chosen={view.mode?.level}
            onChoose={(level) => send({ type: 'mode', profile, model, level })}
          />
        </div>
      )}
      {view.settings.map((shown) => (
        <SettingRow
          key={shown.setting.id}
          shown={shown}
          given={hasModes ? 'From mode' : 'Unchanged'}
          onSet={(level) => send({ type: 'set', profile, model, setting: shown.setting.id, level })}
        />
      ))}
    </Card>
  );
}
