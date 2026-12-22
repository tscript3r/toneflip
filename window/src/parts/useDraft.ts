import { useEffect, useRef, useState } from 'react';

/** Milliseconds that a change waits for the state to have it too. */
const PATIENCE = 1000;

/**
 * Shows what the user sets before the state has it. Setting null means: show what the state says.
 *
 * The state catches up one change at a time. The changes wait in a list, so that an older state is never taken for the
 * last change, even if both have the same value.
 */
export function useDraft<Value>(value: Value, send: (value: Value) => void): [Value, (value: Value) => void] {
  const [waiting, setWaiting] = useState<Value[]>([]);
  const timer = useRef<ReturnType<typeof setTimeout>>(undefined);
  const reached = JSON.stringify(value);

  useEffect(() => {
    setWaiting((waiting) => waiting.slice(waiting.findIndex((one) => JSON.stringify(one) === reached) + 1));
  }, [reached]);

  useEffect(() => () => clearTimeout(timer.current), []);

  const change = (next: Value) => {
    setWaiting((waiting) => [...waiting, next]);
    clearTimeout(timer.current);
    timer.current = setTimeout(() => setWaiting([]), PATIENCE);
    send(next);
  };
  return [waiting.at(-1) ?? value, change];
}
