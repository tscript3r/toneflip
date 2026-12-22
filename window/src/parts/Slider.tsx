import css from './Slider.module.css';

interface Props {
  label: string;
  /** Null: not known. */
  value: number | null;
  lowest?: number;
  highest: number;
  step?: number;
  /** The value in words, for screen readers. */
  text: string;
  /** The profile sets this itself. */
  lit: boolean;
  disabled?: boolean;
  onChange: (value: number) => void;
}

export function Slider({ label, value, lowest = 0, highest, step = 1, text, lit, disabled, onChange }: Props) {
  const shown = value ?? (lowest + highest) / 2;
  const at = `${(100 * (shown - lowest)) / (highest - lowest)}%`;
  return (
    <div className={css.slider} data-lit={lit}>
      <div className={css.fill} style={{ width: at }} />
      <input
        className={css.input}
        type="range"
        aria-label={label}
        aria-valuetext={text}
        min={lowest}
        max={highest}
        step={step}
        value={shown}
        disabled={disabled}
        onChange={(event) => onChange(event.target.valueAsNumber)}
      />
      <div className={css.thumb} style={{ left: at }} />
    </div>
  );
}
