import type { KeyboardEvent } from 'react';
import css from './Menu.module.css';

interface Props {
  label: string;
  items: { name: string; onChoose: () => void }[];
}

/** What can be done with something that was clicked. */
export function Menu({ label, items }: Props) {
  return (
    <div
      role="menu"
      tabIndex={-1}
      aria-label={label}
      className={css.menu}
      onKeyDown={moveFocus}
      onContextMenu={(event) => event.preventDefault()}
    >
      {items.map(({ name, onChoose }) => (
        <button key={name} type="button" role="menuitem" className={css.item} onClick={onChoose}>
          {name}
        </button>
      ))}
    </div>
  );
}

function moveFocus({ key, currentTarget }: KeyboardEvent) {
  const step = key === 'ArrowDown' ? 1 : key === 'ArrowUp' ? -1 : 0;
  if (!step) return;
  const items = [...currentTarget.querySelectorAll('button')];
  const now = items.indexOf(document.activeElement as HTMLButtonElement);
  items.at((now + step) % items.length)?.focus();
}
