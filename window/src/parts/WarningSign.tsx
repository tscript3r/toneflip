import css from './WarningSign.module.css';

export function WarningSign({ size }: { size: number }) {
  return (
    <svg className={css.sign} width={size} height={size} viewBox="0 0 26 26" aria-hidden="true">
      <rect x="2" y="2" width="22" height="22" rx="6" strokeWidth="2" />
      <path d="M13 7.5 V14 M13 18.2 V18.3" strokeWidth="2.6" />
    </svg>
  );
}
