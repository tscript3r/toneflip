import { useEffect, useRef, useState } from 'react';
import { RemoveQuestion } from '../profile/RemoveQuestion';
import type { ProfileId } from '../protocol';
import css from './ProfileMenu.module.css';

interface Props {
  profile: ProfileId;
  /** The point that was clicked. */
  left: number;
  top: number;
}

/** The menu of a right click on a profile. Escape and any click somewhere else close it. */
export function ProfileMenu({ profile, left, top }: Props) {
  const [asking, setAsking] = useState(false);
  const menu = useRef<HTMLDivElement>(null);
  const close = () => menu.current?.hidePopover();

  useEffect(() => {
    const opened = menu.current;
    opened?.showPopover();
    opened?.querySelector('button')?.focus();
    // The browser closes it with a left click only. `true`: before the same click opens the next menu.
    const onRightClick = () => opened?.hidePopover();
    window.addEventListener('contextmenu', onRightClick, true);
    return () => window.removeEventListener('contextmenu', onRightClick, true);
  }, []);

  return (
    <div ref={menu} popover="auto" className={css.menu} style={{ left, top }}>
      {asking ? (
        <div className={css.question}>
          <RemoveQuestion profile={profile} onRemoved={close} onKeep={close} />
        </div>
      ) : (
        <div role="menu" aria-label={profile}>
          <button type="button" role="menuitem" className={css.item} onClick={() => setAsking(true)}>
            Remove this profile
          </button>
        </div>
      )}
    </div>
  );
}
