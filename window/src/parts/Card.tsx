import type { ComponentProps } from 'react';
import css from './Card.module.css';

export function Card({ className = '', ...props }: ComponentProps<'section'>) {
  return <section className={`${css.card} ${className}`} {...props} />;
}
