import { type MouseEvent, useState } from 'react';
import { keepInView } from '../keepInView';
import { Curve } from '../parts/Curve';
import { DESKTOP, type Profile } from '../protocol';
import { area, toneOf } from '../tone';
import type { View } from '../view';
import { ProfileMenu } from './ProfileMenu';
import css from './Sidebar.module.css';

interface Props {
  profile: Profile;
  view: View;
  /** This profile is on now. */
  on: boolean;
  current: boolean;
  onOpen: () => void;
}

export function ProfileEntry({ profile, view, on, current, onOpen }: Props) {
  const [menu, setMenu] = useState<{ click: number; left: number; top: number }>();
  const isDesktop = profile.name === DESKTOP;
  const game = view.mode ? `${view.mode.name} mode` : profile.programs[0];
  const openMenu = ({ timeStamp, clientX, clientY }: MouseEvent) =>
    setMenu({ click: timeStamp, left: clientX, top: clientY });
  return (
    <>
      <button
        type="button"
        className={css.profile}
        ref={current ? keepInView : undefined}
        aria-current={current ? 'page' : undefined}
        onClick={onOpen}
        onContextMenu={isDesktop ? undefined : openMenu}
      >
        <Curve area={area(toneOf(view))} size="small" />
        <span className={css.words}>
          <span className={css.name}>{profile.name}</span>
          <span className={css.note}>{isDesktop ? 'For everything else' : game}</span>
        </span>
        {on && <span className={css.dot} role="img" aria-label="On now" />}
      </button>
      {/* With a key, every click gets a new menu, which opens at its place. */}
      {menu && <ProfileMenu key={menu.click} profile={profile.name} left={menu.left} top={menu.top} />}
    </>
  );
}
