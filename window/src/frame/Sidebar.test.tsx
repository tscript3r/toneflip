import { fireEvent, render, screen, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { expect, test, vi } from 'vitest';
import { DESKTOP, type State } from '../protocol';
import { monitorsOf, RACING, sample, TARKOV } from '../test/sample';
import { fakeTauri } from '../test/tauri';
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
    'DesktopFor everything else',
    'Escape from TarkovFPS mode',
    'Hunt: ShowdownRTS/RPG mode',
    'Counter-Strike 2Racing mode',
    'Cyberpunk 2077Cinema mode',
    '+Add',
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
  expect(entry(/Desktop/).textContent).toBe('DesktopFor everything else');
});

test('marks the profile that is on, and draws all of them in the colours of the app icon', () => {
  show(sample({ active: RACING }));
  expect(within(entry(/Counter-Strike/)).getByRole('img', { name: 'On now' })).toBeDefined();
  expect(screen.getAllByRole('img')).toHaveLength(1);
  expect(curveOf(/Counter-Strike/)).toMatch(/^url/);
  expect(curveOf(/Tarkov/)).toMatch(/^url/);
});

test('marks what is open, and only that', () => {
  show(sample());
  expect(currents()).toEqual(['Escape from TarkovFPS mode']);
});

test.each<[Page, string]>([
  ['add', '+Add'],
  ['monitors', 'Monitors'],
  ['settings', 'Settings'],
])('marks the page %s', (page, name) => {
  show(sample(), page);
  expect(currents()).toEqual([name]);
});

test('opens profiles and pages', async () => {
  const { onOpenProfile, onOpenPage } = show(sample());
  await userEvent.click(entry(/Desktop/));
  await userEvent.click(entry('Add'));
  await userEvent.click(entry('Monitors'));
  await userEvent.click(entry('Settings'));
  expect(onOpenProfile.mock.calls).toEqual([[DESKTOP]]);
  expect(onOpenPage.mock.calls).toEqual([['add'], ['monitors'], ['settings']]);
});

test('removes a profile with a right click, after a question', async () => {
  const { sent } = fakeTauri();
  const { onOpenProfile } = show(sample());
  const rightClick = () =>
    userEvent.pointer({ keys: '[MouseRight]', target: entry(/Counter-Strike/), coords: { clientX: 90, clientY: 300 } });
  const item = () => screen.getByRole('menuitem', { name: 'Remove this profile' });
  await rightClick();
  const place = screen.getByRole('menu', { name: 'Counter-Strike 2' }).parentElement?.style;
  expect([place?.left, place?.top]).toEqual(['90px', '300px']);
  expect(document.activeElement).toBe(item());
  await userEvent.click(item());
  expect(screen.getByText('Remove Counter-Strike 2 and its settings?')).toBeDefined();
  expect(document.activeElement).toBe(entry('Keep'));
  await userEvent.click(entry('Keep'));
  expect(screen.queryByRole('button', { name: 'Keep' })).toBeNull();
  expect(sent).toEqual([]);

  // It starts from the beginning.
  await rightClick();
  await userEvent.click(item());
  await userEvent.click(entry('Remove'));
  expect(screen.queryByRole('button', { name: 'Remove' })).toBeNull();
  expect(sent).toEqual([{ type: 'remove', profile: RACING }]);
  expect(onOpenProfile).not.toHaveBeenCalled();
});

test('closes a profile’s menu with a right click somewhere else', () => {
  show(sample());
  fireEvent.contextMenu(entry(/Counter-Strike/));
  fireEvent.contextMenu(entry(/Tarkov/));
  expect(screen.getAllByRole('menu').map((menu) => menu.ariaLabel)).toEqual(['Escape from Tarkov']);
  fireEvent.contextMenu(document.body);
  expect(screen.queryByRole('menu')).toBeNull();
});

test('has no menu for the Desktop, not even the browser’s own', () => {
  show(sample());
  const isBrowsersMenuOpen = fireEvent.contextMenu(entry(/^Desktop/));
  expect(isBrowsersMenuOpen).toBe(false);
  expect(screen.queryByRole('menu')).toBeNull();
});

test('scrolls to the profile that is open', () => {
  const scroll = vi.spyOn(Element.prototype, 'scrollIntoView').mockClear();
  show(sample());
  expect(scroll.mock.instances).toEqual([entry(/Tarkov/)]);
});
