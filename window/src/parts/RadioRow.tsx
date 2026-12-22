import type { ReactNode } from 'react';
import { keepInView } from '../keepInView';
import css from './RadioRow.module.css';

interface Props {
  size: 'small' | 'large';
  /** The rows of one list have the same group. */
  group: string;
  checked: boolean;
  onChoose: () => void;
  children: ReactNode;
}

export function RadioRow({ size, group, checked, onChoose, children }: Props) {
  return (
    <label className={`${css.row} ${css[size]}`} ref={checked ? keepInView : undefined}>
      <input type="radio" name={group} checked={checked} onChange={onChoose} />
      {children}
    </label>
  );
}
