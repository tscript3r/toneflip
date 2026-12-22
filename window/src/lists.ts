const and = new Intl.ListFormat('en-GB');
const or = new Intl.ListFormat('en-GB', { type: 'disjunction' });

/** "A, B and C" */
export const allOf = (names: string[]) => and.format(names);

/** "A, B or C" */
export const oneOf = (names: string[]) => or.format(names);
