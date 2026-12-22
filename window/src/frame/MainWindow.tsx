import { useState } from 'react';
import { AddPage } from '../add/AddPage';
import { send } from '../bridge';
import { FirstStart } from '../first/FirstStart';
import { MonitorsPage } from '../monitors/MonitorsPage';
import { ProfilePage } from '../profile/ProfilePage';
import { DESKTOP, type ModelId, type ProfileId, type State } from '../protocol';
import { SettingsPage } from '../settings/SettingsPage';
import css from './MainWindow.module.css';
import type { Page } from './page';
import { Sidebar } from './Sidebar';
import { TitleBar } from './TitleBar';

export function MainWindow({ state }: { state: State }) {
  const [page, setPage] = useState<Page>('profile');
  const [open, setOpen] = useState(state.active);
  const [model, setModel] = useState<ModelId>();
  const profile = state.profiles.find(({ name }) => name === open) ?? state.profiles[0];

  const openProfile = (name: ProfileId) => {
    if (state.reason === 'showing' && state.active !== name) send({ type: 'show', profile: null });
    setOpen(name);
    setPage('profile');
  };
  const openDesktop = () => openProfile(DESKTOP);

  if (!state.welcomed) {
    return (
      <div className={css.window}>
        <TitleBar />
        <FirstStart state={state} onAddGame={() => setPage('add')} />
      </div>
    );
  }
  return (
    <div className={css.window}>
      <TitleBar />
      <Sidebar state={state} page={page} open={profile.name} onOpenProfile={openProfile} onOpenPage={setPage} />
      {/* With a key, a page starts at its top and without the drafts of the page before it. */}
      <main key={page === 'profile' ? `profile ${profile.name}` : page} className={css.main}>
        <div className={css.page}>
          {page === 'profile' && (
            <ProfilePage
              state={state}
              profile={profile}
              model={model}
              onChooseModel={setModel}
              onOpenMonitors={() => setPage('monitors')}
              onRemoved={openDesktop}
            />
          )}
          {page === 'add' && <AddPage state={state} onAdded={openProfile} onCancel={() => setPage('profile')} />}
          {page === 'monitors' && <MonitorsPage state={state} onOpenDesktop={openDesktop} />}
          {page === 'settings' && <SettingsPage state={state} />}
        </div>
      </main>
    </div>
  );
}
