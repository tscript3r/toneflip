import { useState } from 'react';
import { Menu } from '../parts/Menu';
import { Popup } from '../parts/Popup';
import { RemoveQuestion } from '../profile/RemoveQuestion';
import type { ProfileId } from '../protocol';
import css from './ProfileMenu.module.css';

interface Props {
  profile: ProfileId;
  /** The point that was clicked. */
  left: number;
  top: number;
}

/** The menu of a right click on a profile. */
export function ProfileMenu({ profile, left, top }: Props) {
  const [asking, setAsking] = useState(false);
  return (
    <Popup left={left} top={top}>
      {(close) =>
        asking ? (
          <div className={css.question}>
            <RemoveQuestion profile={profile} onRemoved={close} onKeep={close} />
          </div>
        ) : (
          <Menu label={profile} items={[{ name: 'Remove this profile', onChoose: () => setAsking(true) }]} />
        )
      }
    </Popup>
  );
}
