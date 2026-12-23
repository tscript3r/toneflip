import type { Monitor, Setting } from '../protocol';

const ORDER = [
  'brightness',
  'contrast',
  'saturation',
  'vivid-pixel',
  'gamma',
  'temperature',
  'red',
  'green',
  'blue',
  'shadow-boost',
  'blue-light-filter',
  'overdrive',
];
const COLOURS = ['red', 'green', 'blue'];

/** Names what profiles can change on a monitor, the best-known settings first. */
export function abilities({ modes, settings }: Monitor): string[] {
  const place = ({ id }: Setting) => (ORDER.includes(id) ? ORDER.indexOf(id) : ORDER.length);
  const names = settings
    .toSorted((one, other) => place(one) - place(other))
    .map(({ id, name }) => (COLOURS.includes(id) ? 'Red, green, blue' : name));
  return [...new Set(modes.length > 0 ? ['Picture mode', ...names] : names)];
}
