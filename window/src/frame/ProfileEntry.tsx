import { keepInView } from '../keepInView';
import { Curve } from '../parts/Curve';
import { DESKTOP, type Profile } from '../protocol';
import { area, toneOf } from '../tone';
import type { View } from '../view';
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
  const game = view.mode ? `${view.mode.name} mode` : profile.programs[0];
  return (
    <button
      type="button"
      className={css.profile}
      ref={current ? keepInView : undefined}
      aria-current={current ? 'page' : undefined}
      onClick={onOpen}
    >
      <Curve area={area(toneOf(view))} size="small" lit={on} />
      <span className={css.words}>
        <span className={css.name}>{profile.name}</span>
        <span className={css.note}>{profile.name === DESKTOP ? 'When no game is visible' : game}</span>
      </span>
      {on && <span className={css.dot} role="img" aria-label="On now" />}
    </button>
  );
}
