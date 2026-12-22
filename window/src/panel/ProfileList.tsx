import { useId } from 'react';
import { send } from '../bridge';
import { RadioRow } from '../parts/RadioRow';
import type { Profile, ProfileId } from '../protocol';
import css from './ProfileList.module.css';

export function ProfileList({ profiles, active }: { profiles: Profile[]; active: ProfileId }) {
  const group = useId();
  return (
    <div className={css.profiles} role="radiogroup" aria-label="Profile">
      {profiles.map(({ name }) => (
        <RadioRow
          key={name}
          size="small"
          group={group}
          checked={name === active}
          onChoose={() => send({ type: 'pick', profile: name })}
        >
          <span className={css.name}>{name}</span>
        </RadioRow>
      ))}
    </div>
  );
}
