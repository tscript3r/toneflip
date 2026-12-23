import { type ReactNode, useEffect, useRef, useState } from 'react';
import css from './Popup.module.css';

interface Props {
  left: number;
  top: number;
  children: (close: () => void) => ReactNode;
}

/** Opens above the page at this place. Escape and any click somewhere else close it for good. */
export function Popup({ left, top, children }: Props) {
  const [isOpen, setOpen] = useState(true);
  const popup = useRef<HTMLDivElement>(null);

  useEffect(() => {
    const opened = popup.current;
    opened?.showPopover();
    opened?.querySelector<HTMLElement>('button, input')?.focus();
    // The browser closes it with a left click only. `true`: before the same click opens the next one.
    const onRightClick = ({ target }: MouseEvent) => {
      if (!opened?.contains(target as Node)) opened?.hidePopover();
    };
    window.addEventListener('contextmenu', onRightClick, true);
    return () => window.removeEventListener('contextmenu', onRightClick, true);
  }, []);

  return (
    <div
      ref={popup}
      popover="auto"
      className={css.popup}
      style={{ left, top }}
      onToggle={({ newState }) => setOpen(newState === 'open')}
    >
      {isOpen && children(() => popup.current?.hidePopover())}
    </div>
  );
}
