import { Fragment } from 'react';
import { Problems } from '../problems/Problems';
import { DESKTOP, type ModelId, type Profile, type State } from '../protocol';
import { toneOf } from '../tone';
import { mainMonitor, viewOf } from '../view';
import { ColourTest } from './ColourTest';
import { GraphicsSettings } from './GraphicsSettings';
import { MonitorSettings } from './MonitorSettings';
import { NoMonitor } from './NoMonitor';
import { ProfileHeader } from './ProfileHeader';
import css from './ProfilePage.module.css';
import { RemoveGame } from './RemoveGame';
import { ShadowTest } from './ShadowTest';
import { StatusBar } from './StatusBar';
import { ToneCurve } from './ToneCurve';

interface Props {
  state: State;
  profile: Profile;
  /** The monitor that the user chose to edit. */
  model: ModelId | undefined;
  onChooseModel: (model: ModelId) => void;
  onOpenMonitors: () => void;
  onRemoved: () => void;
}

export function ProfilePage({ state, profile, model, onChooseModel, onOpenMonitors, onRemoved }: Props) {
  // A profile has one look per model, so two equal monitors are one choice.
  const monitors = state.monitors.filter(
    (one, at, all) => one.allowed && all.findIndex((other) => other.model === one.model) === at,
  );
  const monitor = monitors.find((one) => one.model === model) ?? monitors[0];
  const view = viewOf(state, profile, monitor ?? mainMonitor(state));
  return (
    <>
      <StatusBar state={state} />
      <Problems problems={state.problems} place="page" />
      <ProfileHeader profile={profile} showing={state.reason === 'showing' && state.active === profile.name} />
      <div className={css.columns}>
        <div className={css.settings}>
          {monitor ? (
            <Fragment key={monitor.model}>
              <MonitorSettings
                profile={profile.name}
                monitor={monitor}
                monitors={monitors}
                view={view}
                onChooseModel={onChooseModel}
              />
              <GraphicsSettings profile={profile.name} monitor={monitor} graphics={view.graphics} />
            </Fragment>
          ) : (
            <NoMonitor onOpenMonitors={onOpenMonitors} />
          )}
        </div>
        <div className={css.tests}>
          <ToneCurve tone={toneOf(view)} />
          <ShadowTest />
          <ColourTest />
        </div>
      </div>
      {profile.name !== DESKTOP && <RemoveGame game={profile.name} onRemoved={onRemoved} />}
    </>
  );
}
