import css from './Curve.module.css';
import { LampToSky } from './LampToSky';

interface Props {
  /** The lit area as an SVG path, 36 wide and 36 high. */
  area: string;
  size: 'small' | 'medium' | 'large';
  /** False: grey, for a picture that is not in use now. */
  lit?: boolean;
}

export function Curve({ area, size, lit = true }: Props) {
  return (
    <svg className={`${css.curve} ${css[size]}`} viewBox="0 0 36 36" aria-hidden="true">
      {lit ? <LampToSky area={area} /> : <path d={area} fill="#A6A6A6" />}
    </svg>
  );
}
