import type { Monitor } from '../protocol';

/** Whether a test has the monitor for itself. A failed one has ended. */
export const isTesting = ({ test }: Monitor) => test !== null && test.step !== 'failed';
