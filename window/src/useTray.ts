import { useEffect, useState } from 'react';
import { onState, send } from './bridge';
import type { State } from './protocol';

/** The tray program's state, once it has sent one. */
export function useTray(): State | undefined {
  const [state, setState] = useState<State>();
  useEffect(() => {
    const listening = onState(setState);
    // The answer is the first state, so the page has to listen before it asks.
    listening.then(() => send({ type: 'ready' }));
    return () => {
      listening.then((stop) => stop());
    };
  }, []);
  return state;
}
