import { useId } from 'react';
import css from './Choice.module.css';

interface Props<Value> {
  label: string;
  options: { value: Value; name: string }[];
  chosen: Value | undefined;
  onChoose: (value: Value) => void;
  shape?: 'row' | 'roomy' | 'tiles';
  /** Nobody chose this option: it is what applies anyway. Choosing it again is a choice. */
  given?: boolean;
  disabled?: boolean;
}

export function Choice<Value extends string | number>(props: Props<Value>) {
  const { label, options, chosen, onChoose, shape = 'row', given = false, disabled } = props;
  const name = useId();
  return (
    <div role="radiogroup" aria-label={label} className={css[shape]} data-given={given}>
      {options.map(({ value, name: text }) => {
        const choose = () => onChoose(value);
        return (
          <label key={value} className={css.option}>
            <input
              type="radio"
              name={name}
              checked={value === chosen}
              disabled={disabled}
              onChange={choose}
              onClick={given && value === chosen ? choose : undefined}
            />
            {text}
          </label>
        );
      })}
    </div>
  );
}
