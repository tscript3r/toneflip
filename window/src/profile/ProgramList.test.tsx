import { act, fireEvent, render, screen, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { beforeEach, expect, test, vi } from 'vitest';
import type { ProfileId, ProgramName, State } from '../protocol';
import { profileOf, RACING, sample, TARKOV } from '../test/sample';
import { fakeTauri } from '../test/tauri';
import { ProgramList } from './ProgramList';

let tauri: ReturnType<typeof fakeTauri>;
beforeEach(() => {
  tauri = fakeTauri();
});

const list = (state: State, name: ProfileId = TARKOV) => <ProgramList state={state} profile={profileOf(state, name)} />;
const button = (name: string) => screen.getByRole<HTMLButtonElement>('button', { name });
const plus = () => button('Add another program');
const field = () => screen.getByRole<HTMLInputElement>('combobox');
const items = () => screen.getAllByRole('menuitem').map(({ textContent }) => textContent);
const choose = (name: string) => userEvent.click(screen.getByRole('menuitem', { name }));
/** What was sent, without the questions for the open programs. */
const sent = () => tauri.sent.filter(({ type }) => type !== 'programs');
const withPrograms = (...programs: string[]) => {
  const state = sample();
  profileOf(state, TARKOV).programs = programs as ProgramName[];
  return state;
};

test('a right click on a program offers to edit or delete it', async () => {
  render(list(sample()));
  // The browser's own menu stays closed.
  expect(fireEvent.contextMenu(button('EscapeFromTarkovArena.exe'))).toBe(false);
  expect(screen.getByRole('menu', { name: 'EscapeFromTarkovArena.exe' })).toBeDefined();
  expect(items()).toEqual(['Edit', 'Delete']);
  expect(fireEvent.contextMenu(screen.getByRole('menu'))).toBe(false);
  await choose('Delete');
  expect(sent()).toEqual([{ type: 'change-program', program: 'EscapeFromTarkovArena.exe', to: null }]);
  expect(screen.queryByRole('menu')).toBeNull();
});

test('the only program can’t be deleted', () => {
  render(list(sample(), RACING));
  fireEvent.contextMenu(button('cs2.exe'));
  expect(items()).toEqual(['Edit']);
});

test('the menu can be used with the keyboard', async () => {
  render(list(sample()));
  button('EscapeFromTarkov.exe').focus();
  await userEvent.keyboard('{Enter}');
  const focused = () => document.activeElement?.textContent;
  expect(focused()).toBe('Edit');
  for (const [key, name] of [
    ['ArrowDown', 'Delete'],
    ['ArrowDown', 'Edit'],
    ['ArrowUp', 'Delete'],
    ['a', 'Delete'],
  ]) {
    await userEvent.keyboard(`{${key}}`);
    expect(focused()).toBe(name);
  }
});

test('the plus adds a program', async () => {
  const { rerender } = render(list(sample()));
  await userEvent.click(plus());
  expect(document.activeElement).toBe(field());
  expect(button('Add').disabled).toBe(true);
  const suggested = [...document.querySelectorAll('datalist option')].map((option) => option.getAttribute('value'));
  expect(suggested).toEqual(sample().programs.map(({ program }) => program));

  await userEvent.type(field(), 'launcher{Enter}');
  expect(sent()).toEqual([{ type: 'add', name: TARKOV, program: 'launcher', look: '' }]);
  expect(field().value).toBe('launcher');
  rerender(list(withPrograms('EscapeFromTarkov.exe', 'Launcher.exe')));
  expect(screen.queryByRole('combobox')).toBeNull();
});

test('a program can be chosen as a file, and the form can be left', async () => {
  render(list(sample()));
  await userEvent.click(plus());
  await userEvent.upload(screen.getByLabelText('Browse'), new File([], 'game.exe'));
  expect(field().value).toBe('game.exe');
  await userEvent.click(button('Cancel'));
  expect(screen.queryByRole('combobox')).toBeNull();
  expect(sent()).toEqual([]);
});

test('editing changes the file name, and says why it can’t', async () => {
  const { rerender } = render(list(sample()));
  fireEvent.contextMenu(button('EscapeFromTarkov.exe'));
  await choose('Edit');
  expect(field().value).toBe('EscapeFromTarkov.exe');
  await userEvent.clear(field());
  await userEvent.type(field(), 'EscapeFromTarkovArena');
  await userEvent.click(button('Save'));
  const command = { type: 'change-program', program: 'EscapeFromTarkov.exe', to: 'EscapeFromTarkovArena' };
  expect(sent()).toEqual([command]);
  // The profile already has a program with this name, but the old one is still there.
  rerender(list({ ...sample(), error: 'It already belongs to Escape from Tarkov.' }));
  expect((await screen.findByRole('alert')).textContent).toBe('It already belongs to Escape from Tarkov.');

  await userEvent.type(field(), '2');
  await userEvent.click(button('Save'));
  expect(screen.queryByRole('alert')).toBeNull();
  rerender(list(withPrograms('EscapeFromTarkovArena2.exe', 'EscapeFromTarkovArena.exe')));
  expect(screen.queryByRole('combobox')).toBeNull();
});

test('other letters are a change too', async () => {
  render(list(sample()));
  fireEvent.contextMenu(button('EscapeFromTarkov.exe'));
  await choose('Edit');
  await userEvent.clear(field());
  await userEvent.type(field(), 'escapefromtarkov.exe{Enter}');
  expect(sent()).toHaveLength(1);
  expect(screen.queryByRole('combobox')).toBeNull();
});

test('the form stays inside of the window and keeps the browser’s menu for pasting', async () => {
  render(list(sample()));
  vi.spyOn(plus(), 'getBoundingClientRect').mockReturnValue(new DOMRect(window.innerWidth - 50, 20, 32, 32));
  await userEvent.click(plus());
  const form = field().closest<HTMLElement>('[popover]');
  expect([form?.style.left, form?.style.top]).toEqual([`${window.innerWidth - 364}px`, '58px']);
  expect(fireEvent.contextMenu(field())).toBe(true);
  expect(within(form as HTMLElement).getByRole('combobox')).toBeDefined();
});

test('asks for the open programs only while the form is open', () => {
  vi.useFakeTimers();
  render(list(sample()));
  expect(tauri.sent).toEqual([]);
  fireEvent.click(plus());
  act(() => vi.advanceTimersByTime(2000));
  expect(tauri.sent).toHaveLength(2);
  fireEvent.contextMenu(document.body);
  act(() => vi.advanceTimersByTime(4000));
  expect(tauri.sent).toHaveLength(2);
});
