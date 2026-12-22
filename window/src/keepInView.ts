/** A `ref` for the chosen entry of a list that can be longer than its place. */
export const keepInView = (entry: HTMLElement | null) => entry?.scrollIntoView({ block: 'nearest' });
