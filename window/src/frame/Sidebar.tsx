import type { ProfileId, State } from '../protocol';
import { REPOSITORY } from '../repository';
import { mainMonitor, viewOf } from '../view';
import { NewVersion } from './NewVersion';
import { ProfileEntry } from './ProfileEntry';
import type { Page } from './page';
import css from './Sidebar.module.css';

interface Props {
  state: State;
  page: Page;
  /** The profile that is open while `page` is a profile. */
  open: ProfileId;
  onOpenProfile: (profile: ProfileId) => void;
  onOpenPage: (page: Page) => void;
}

export function Sidebar({ state, page, open, onOpenProfile, onOpenPage }: Props) {
  const monitor = mainMonitor(state);
  const link = (to: Page) => ({
    type: 'button' as const,
    'aria-current': page === to ? ('page' as const) : undefined,
    onClick: () => onOpenPage(to),
  });
  return (
    // The browser's own menu is of no use here.
    <nav className={css.sidebar} aria-label="Profiles and settings" onContextMenu={(event) => event.preventDefault()}>
      <h2 className={css.heading}>Profiles</h2>
      <div className={css.profiles}>
        {state.profiles.map((profile) => (
          <ProfileEntry
            key={profile.name}
            profile={profile}
            view={viewOf(state, profile, monitor)}
            on={profile.name === state.active}
            current={page === 'profile' && profile.name === open}
            onOpen={() => onOpenProfile(profile.name)}
          />
        ))}
      </div>
      <button className={css.add} {...link('add')}>
        <span className={css.plus} aria-hidden="true">
          +
        </span>
        Add
      </button>
      {state.news && <NewVersion repository={REPOSITORY} version={state.version} />}
      <button className={css.link} {...link('monitors')}>
        <svg width="20" height="20" viewBox="0 0 20 20" aria-hidden="true">
          <rect x="2" y="3" width="16" height="11" rx="2" />
          <path d="M7 17.5 H13" />
        </svg>
        Monitors
      </button>
      <button className={css.link} {...link('settings')}>
        <svg width="20" height="20" viewBox="0 0 20 20" aria-hidden="true">
          <path d="M3 6 H11 M15 6 H17 M3 14 H5 M9 14 H17" />
          <circle cx="13" cy="6" r="2" />
          <circle cx="7" cy="14" r="2" />
        </svg>
        Settings
      </button>
    </nav>
  );
}
