import { explain } from '../problems/explain';
import type { State } from '../protocol';

const LINES = {
  'no-game': 'On while no added program is visible',
  game: 'On while the program is visible',
  running: 'On while the program runs',
  picked: 'Picked by you',
  showing: 'Shown live from the window',
  paused: 'The monitor stays as it is',
};

/** The panel's heading: which profile is on and why, or what is wrong. */
export function panelStatus({ active, reason, problems }: State): { title: string; line: string; wrong: boolean } {
  // The others are advice about settings that Toneflip can't change.
  const problem = problems.find(({ type }) => type !== 'hdr' && type !== 'nvidia');
  return {
    title: reason === 'paused' ? 'Paused' : active,
    line: problem ? explain(problem).title : LINES[reason],
    wrong: problem !== undefined,
  };
}
