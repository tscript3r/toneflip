import { send } from '../bridge';
import { Button } from '../parts/Button';
import { DESKTOP, type Profile, type State } from '../protocol';
import css from './ProfileHeader.module.css';
import { ProgramList } from './ProgramList';
import { WhenOn } from './WhenOn';

export function ProfileHeader({ state, profile }: { state: State; profile: Profile }) {
  const showing = state.reason === 'showing' && state.active === profile.name;
  return (
    <div className={css.header}>
      <div className={css.words}>
        <h1>{profile.name}</h1>
        {profile.name === DESKTOP ? (
          <p className={css.note}>Used whenever no other profile is on.</p>
        ) : (
          <ProgramList state={state} profile={profile} />
        )}
        {profile.trigger && <WhenOn profile={profile.name} trigger={profile.trigger} />}
      </div>
      <Button kind="main" onClick={() => send({ type: 'show', profile: showing ? null : profile.name })}>
        {showing ? 'Stop showing' : 'Show it now'}
      </Button>
    </div>
  );
}
