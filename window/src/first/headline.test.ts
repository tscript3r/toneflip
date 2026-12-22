import { expect, test } from 'vitest';
import { monitorsOf, sample } from '../test/sample';
import { headline } from './headline';

const [asus] = monitorsOf(sample());
const monitors = (count: number, answering = count) =>
  Array.from({ length: count }, (_, i) => ({ ...asus, answers: i < answering }));
const BACK = 'Toneflip goes back to it whenever no added program is visible.';

test.each([
  [1, 'Your monitor is ready'],
  [2, 'Both monitors are ready'],
  [3, 'All three monitors are ready'],
  [9, 'All nine monitors are ready'],
  [10, 'All 10 monitors are ready'],
])('counts %i monitors', (count, title) => {
  expect(headline(monitors(count)).title).toBe(title);
});

test.each([
  [1, 1, `Its settings right now are saved as your Desktop profile. ${BACK}`],
  [2, 2, `Their settings right now are saved as your Desktop profile. ${BACK}`],
  [2, 1, `The current settings of the others are saved as your Desktop profile. ${BACK}`],
  [2, 0, `As soon as one does, its settings are saved as your Desktop profile. ${BACK}`],
])('says what is saved for %i monitors, of which %i answer', (count, answering, text) => {
  expect(headline(monitors(count, answering)).text).toBe(text);
});

test('says that monitors do not answer', () => {
  expect(headline(monitors(2, 1)).title).toBe('Not every monitor answers');
  expect(headline(monitors(2, 0)).title).toBe('No monitor answers yet');
  expect(headline([]).title).toBe('No monitor answers yet');
});
