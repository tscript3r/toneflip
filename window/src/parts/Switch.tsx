import css from './Switch.module.css';

interface Props {
  label: string;
  /** Shows the label in front of the switch. */
  labelled?: boolean;
  on: boolean;
  onChange: (on: boolean) => void;
}

export function Switch({ label, labelled = false, on, onChange }: Props) {
  return (
    <label className={css.switch}>
      {labelled && label}
      <input
        type="checkbox"
        // biome-ignore lint/a11y/useAriaPropsForRole: a checkbox says by itself whether it is checked
        role="switch"
        aria-label={label}
        checked={on}
        onChange={(event) => onChange(event.target.checked)}
      />
    </label>
  );
}
