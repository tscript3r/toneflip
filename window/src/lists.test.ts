import { expect, test } from 'vitest';
import { allOf, oneOf } from './lists';

test.each([
  [['A'], 'A', 'A'],
  [['A', 'B'], 'A and B', 'A or B'],
  [['A', 'B', 'C'], 'A, B and C', 'A, B or C'],
])('joins %o', (names, all, one) => {
  expect(allOf(names)).toBe(all);
  expect(oneOf(names)).toBe(one);
});
