import type { Support } from '../protocol';

export const SUPPORT: Record<Support, string> = {
  full: 'Full support',
  measured: 'Full support',
  untested: 'Full settings, not tested on this model',
  standard: 'Standard settings',
};

/** Whether all settings are known, and tested on this model. */
export const isFull = (support: Support) => support === 'full' || support === 'measured';
