import css from './MonitorDrawing.module.css';

export function MonitorDrawing({ number, width }: { number: number; width: number }) {
  return (
    <svg
      className={css.drawing}
      width={width}
      height={Math.round((width * 103) / 132)}
      viewBox="0 0 132 103"
      aria-hidden="true"
    >
      <rect x="1" y="1" width="130" height="76" rx="7" />
      <path d="M66 77 V96 M42 101 C42 97 50 96 66 96 C82 96 90 97 90 101" />
      <text x="66" y="50">
        {number}
      </text>
    </svg>
  );
}
