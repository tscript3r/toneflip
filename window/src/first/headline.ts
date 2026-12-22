import type { Monitor } from '../protocol';

const WORDS = ['three', 'four', 'five', 'six', 'seven', 'eight', 'nine'];

/** What the first start says about the monitors. */
export function headline(monitors: Monitor[]): { title: string; text: string } {
  const back = 'Toneflip goes back to it whenever no added program is visible.';
  const count = monitors.length;
  const answering = monitors.filter(({ answers }) => answers).length;
  if (answering === 0)
    return {
      title: 'No monitor answers yet',
      text: `As soon as one does, its settings are saved as your Desktop profile. ${back}`,
    };
  if (answering < count)
    return {
      title: 'Not every monitor answers',
      text: `The current settings of the others are saved as your Desktop profile. ${back}`,
    };
  if (count === 1)
    return {
      title: 'Your monitor is ready',
      text: `Its settings right now are saved as your Desktop profile. ${back}`,
    };
  return {
    title: count === 2 ? 'Both monitors are ready' : `All ${WORDS[count - 3] ?? count} monitors are ready`,
    text: `Their settings right now are saved as your Desktop profile. ${back}`,
  };
}
