import type { ComponentProps } from 'react';
import css from './TextField.module.css';

export function TextField({ className = '', ...props }: Omit<ComponentProps<'input'>, 'type'>) {
  return <input type="text" className={`${css.field} ${className}`} autoComplete="off" spellCheck="false" {...props} />;
}
