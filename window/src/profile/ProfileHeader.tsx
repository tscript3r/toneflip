import { send } from '../bridge';
import { Button } from '../parts/Button';
import { DESKTOP, type Profile } from '../protocol';
import css from './ProfileHeader.module.css';
import { WhenOn } from './WhenOn';

/** `showing`: this profile is shown live. */
export function ProfileHeader({ profile, showing }: { profile: Profile; showing: boolean }) {
  return (
    <div className={css.header}>
      <div className={css.words}>
        <h1>{profile.name}</h1>
        {profile.name === DESKTOP ? (
          <p className={css.note}>Used whenever no other profile is on.</p>
        ) : (
          <ul className={css.programs}>
            {profile.programs.map((program) => (
              <li key={program}>{program}</li>
            ))}
          </ul>
        )}
        {profile.trigger && <WhenOn profile={profile.name} trigger={profile.trigger} />}
      </div>
      <Button kind="main" onClick={() => send({ type: 'show', profile: showing ? null : profile.name })}>
        {showing ? 'Stop showing' : 'Show it now'}
      </Button>
    </div>
  );
}
