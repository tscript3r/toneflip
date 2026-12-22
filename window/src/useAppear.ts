import { useEffect } from 'react';
import { appear } from './bridge';

/** Shows the hidden window once its page is `drawn`. With `follow` it then reports every new height of the page. */
export function useAppear(drawn: boolean, follow: boolean) {
  useEffect(() => {
    if (!drawn) return;
    const tell = () => appear(document.body.offsetHeight);
    const sizes = follow ? new ResizeObserver(tell) : undefined;
    // Two frames later the page is on the screen. An observer reports the first height by itself.
    let frame = requestAnimationFrame(() => {
      frame = requestAnimationFrame(() => (sizes ? sizes.observe(document.body) : tell()));
    });
    return () => {
      cancelAnimationFrame(frame);
      sizes?.disconnect();
    };
  }, [drawn, follow]);
}
