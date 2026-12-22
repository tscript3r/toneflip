import css from './Curve.module.css';

interface Props {
  /** The lit area as an SVG path, 36 wide and 36 high. */
  area: string;
  size: 'small' | 'medium' | 'large';
  lit: boolean;
}

export function Curve({ area, size, lit }: Props) {
  return (
    <svg className={`${css.curve} ${css[size]}`} viewBox="0 0 36 36" aria-hidden="true">
      <path d={area} fill={lit ? '#FFFFFF' : '#A6A6A6'} />
    </svg>
  );
}
