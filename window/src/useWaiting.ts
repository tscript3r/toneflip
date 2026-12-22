import { useEffect, useState } from 'react';

/**
 * Waits for an answer that can only be seen as a change in the state. The wait takes at least `shortest` milliseconds,
 * and at most `longest`: an answer can be the same as the one before, and then nothing changes.
 */
export function useWaiting(answer: unknown, shortest: number, longest: number): [boolean, () => void] {
  const [asked, setAsked] = useState<{ at: number; before: unknown }>();
  useEffect(() => {
    if (!asked) return;
    const end = asked.at + (answer === asked.before ? longest : shortest);
    const timer = setTimeout(() => setAsked(undefined), Math.max(0, end - Date.now()));
    return () => clearTimeout(timer);
  }, [asked, answer, shortest, longest]);
  return [asked !== undefined, () => setAsked({ at: Date.now(), before: answer })];
}
