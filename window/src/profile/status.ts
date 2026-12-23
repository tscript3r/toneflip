import { allOf, oneOf } from '../lists';
import type { Monitor, State } from '../protocol';

/** What is on and why, in words. */
export function statusOf({ active, reason, monitors }: State): { title: string; text: string } {
  const allowed = monitors.filter(({ allowed }) => allowed);
  const showing = () => allOf(names(allowed.filter(({ profile }) => profile === active)));
  const why = {
    showing: 'You see every change live until you stop.',
    'no-game': `No added program is visible on ${oneOf(names(allowed))}.`,
    game: `The program is visible on ${showing()}.`,
    running: `It stays on ${showing()} until the program ends.`,
    picked: 'You picked it. It stays until an added program appears or disappears.',
    paused: 'The monitor stays as it is until you turn this back on.',
  };
  const titles = { showing: `Showing ${active}`, paused: 'Paused' };
  return {
    title: reason in titles ? titles[reason as keyof typeof titles] : `${active} is on`,
    text: allowed.length > 0 ? why[reason] : 'No monitor may be changed yet.',
  };
}

const names = (monitors: Monitor[]) => [...new Set(monitors.map(({ shortName }) => `the ${shortName}`))];
