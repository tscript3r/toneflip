import type { State } from '../protocol';
import { REPOSITORY } from '../repository';
import { About } from './About';
import { AppSettings } from './AppSettings';
import { Promises } from './Promises';
import css from './SettingsPage.module.css';

export function SettingsPage({ state }: { state: State }) {
  return (
    <>
      <h1 className={css.heading}>Settings</h1>
      <div className={css.columns}>
        <div className={css.app}>
          <AppSettings autostart={state.autostart} news={state.news} theme={state.theme} />
          <About version={state.version} repository={REPOSITORY} />
        </div>
        <Promises />
      </div>
    </>
  );
}
