import type { ComponentProps } from 'react';
import css from './Button.module.css';

interface Props extends ComponentProps<'button'> {
  /** `text` looks like a link. */
  kind?: 'main' | 'plain' | 'text';
}

export function Button({ kind = 'plain', ...props }: Props) {
  return <button type="button" className={css[kind]} {...props} />;
}
