import { open, send } from '../bridge';
import { allOf } from '../lists';
import type { Problem } from '../protocol';

interface Explanation {
  title: string;
  text: string;
  /** What the button says and does. */
  button: string;
  act: () => void;
}

/** Rust's errors start with a small letter, and Windows' own sentences already have a full stop. */
const sentence = (text: string) => `${text.charAt(0).toUpperCase()}${text.slice(1).replace(/\.$/, '')}.`;

const lookAgain = () => send({ type: 'look-again' });
const openFolder = { button: 'Open folder', act: () => open('folder') };

export function explain(problem: Problem): Explanation {
  switch (problem.type) {
    case 'silent':
      return {
        title: `The ${problem.monitor} does not answer`,
        text: 'Turn it on and check that DDC/CI is on in its own menu. Profiles wait until it answers.',
        button: 'Try again',
        act: lookAgain,
      };
    case 'not-back':
      return {
        title: 'The Desktop profile is not back yet',
        text: `The monitor still shows ${problem.profile}. Toneflip tries again as soon as the monitor answers.`,
        button: 'Try now',
        act: lookAgain,
      };
    case 'refused': {
      const which = problem.settings.length === 1 ? 'this setting' : 'these settings';
      return {
        title: `The ${problem.monitor} did not take ${allOf(problem.settings)}`,
        text: `It may lock ${which} right now, for example in HDR. Everything else is on.`,
        button: 'Try again',
        act: lookAgain,
      };
    }
    case 'hdr':
      return {
        title: 'HDR is on',
        text: 'This monitor may lock its picture settings until you turn HDR off.',
        button: 'Open Windows settings',
        act: () => open('display-settings'),
      };
    case 'nvidia': {
      const { setting, level } = problem;
      const isGamma = setting === 'gamma';
      return {
        title: isGamma ? `NVIDIA’s own gamma is ${(level / 100).toFixed(2)}` : `NVIDIA’s own ${setting} is not neutral`,
        text: `Colours are off before any profile starts. Set ${setting} to ${isGamma ? '1.00' : '50%'} in the NVIDIA panel.`,
        button: 'Open NVIDIA panel',
        act: () => open('nvidia-panel'),
      };
    }
    case 'broken-config':
      return {
        title: 'Your profiles could not be read',
        text: `Toneflip started again with the Desktop profile. The old file is kept as ${problem.kept}.`,
        ...openFolder,
      };
    case 'not-saved':
      return {
        title: 'Your changes are not saved',
        text: `${sentence(problem.why)} Toneflip keeps trying.`,
        ...openFolder,
      };
  }
}
