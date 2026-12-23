/** The tray program adds a missing ending, and takes upper and lower case as the same. */
export const isSame = (one: string, other: string) => full(one) === full(other);
const full = (program: string) => program.toLowerCase().replace(/(\.exe)?$/, '.exe');
