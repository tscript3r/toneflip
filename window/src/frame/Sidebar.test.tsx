import { render, screen, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { expect, test, vi } from 'vitest';
import { DESKTOP, type State } from '../protocol';
import { monitorsOf, RACING, sample, TARKOV } from '../test/sample';
import type { Page } from './page';
import { Sidebar } from './Sidebar';

function show(state: State, page: Page = 'profile', open = TARKOV) {
  const onOpenProfile = vi.fn();
  const onOpenPage = vi.fn();
  render(<Sidebar state={state} page={page} open={open} onOpenProfile={onOpenProfile} onOpenPage={onOpenPage} />);
  return { onOpenProfile, onOpenPage };
}

const entry = (name: string | RegExp) => screen.getByRole('button', { name });
const currents = () => screen.getAllByRole('button', { current: 'page' }).map(({ textContent }) => textContent);
const curveOf = (name: RegExp) => entry(name).querySelector('path')?.getAttribute('fill');

test('names each profile’s picture mode', () => {
  show(sample());
  const notes = screen.getAllByRole('button').map(({ textContent }) => textContent);
  expect(notes).toEqual([
    'DesktopWhen no game is visible',
    'Escape from TarkovFPS mode',
    'Hunt: ShowdownRTS/RPG mode',
    'Counter-Strike 2Racing mode',
    'Cyberpunk 2077Cinema mode',
    '+Add a game',
    'Monitors',
    'Settings',
  ]);
});

test('names a game’s first program if the monitor has no picture modes', () => {
  const state = sample();
  const [asus, lenovo] = monitorsOf(state);
  Object.assign(asus, { allowed: false });
  Object.assign(lenovo, { allowed: true });
  show(state);
  expect(entry(/Tarkov/).textContent).toBe('Escape from TarkovEscapeFromTarkov.exe');
  expect(entry(/Desktop/).textContent).toBe('DesktopWhen no game is visible');
});

test('lights up the profile that is on', () => {
  show(sample({ active: RACING }));
  expect(within(entry(/Counter-Strike/)).getByRole('img', { name: 'On now' })).toBeDefined();
  expect(screen.getAllByRole('img')).toHaveLength(1);
  expect(curveOf(/Counter-Strike/)).toBe('#FFFFFF');
  expect(curveOf(/Tarkov/)).toBe('#A6A6A6');
});

test('marks what is open, and only that', () => {
  show(sample());
  expect(currents()).toEqual(['Escape from TarkovFPS mode']);
});

test.each<[Page, string]>([
  ['add', '+Add a game'],
  ['monitors', 'Monitors'],
  ['settings', 'Settings'],
])('marks the page %s', (page, name) => {
  show(sample(), page);
  expect(currents()).toEqual([name]);
});

test('opens profiles and pages', async () => {
  const { onOpenProfile, onOpenPage } = show(sample());
  await userEvent.click(entry(/Desktop/));
  await userEvent.click(entry('Add a game'));
  await userEvent.click(entry('Monitors'));
  await userEvent.click(entry('Settings'));
  expect(onOpenProfile.mock.calls).toEqual([[DESKTOP]]);
  expect(onOpenPage.mock.calls).toEqual([['add'], ['monitors'], ['settings']]);
});

test('scrolls to the profile that is open', () => {
  const scroll = vi.spyOn(Element.prototype, 'scrollIntoView').mockClear();
  show(sample());
  expect(scroll.mock.instances).toEqual([entry(/Tarkov/)]);
});
