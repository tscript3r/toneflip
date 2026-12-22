import { useEffect } from 'react';
import { send } from '../bridge';

/** Keeps the state's list of open programs up to date. */
export function useOpenPrograms() {
  useEffect(() => {
    const ask = () => send({ type: 'programs' });
    ask();
    const timer = setInterval(ask, 2000);
    return () => clearInterval(timer);
  }, []);
}
