import { LampToSky } from '../parts/LampToSky';
import css from './Logo.module.css';

export function Logo() {
  return (
    <svg className={css.logo} width="256" height="256" viewBox="0 0 256 256" aria-hidden="true">
      <defs>
        <clipPath id="logo-tile">
          <rect width="256" height="256" rx="57.088" />
        </clipPath>
      </defs>
      <g clipPath="url(#logo-tile)">
        <rect width="256" height="256" fill="#2B2B2B" />
        <LampToSky area="M0 211.968 C71.936 211.968 96 179.968 128 128 C160 76.032 184.064 44.032 256 44.032 L256 256 L0 256 Z" />
      </g>
      <rect
        x="2"
        y="2"
        width="252"
        height="252"
        rx="55.088"
        fill="none"
        stroke="#808080"
        strokeOpacity=".5"
        strokeWidth="4"
      />
    </svg>
  );
}
