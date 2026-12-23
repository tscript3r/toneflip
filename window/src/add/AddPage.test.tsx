import { act, fireEvent, render, screen } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { beforeEach, expect, test, vi } from 'vitest';
import type { Profile, ProfileId, ProgramName, State } from '../protocol';
import { monitorsOf, sample, TARKOV } from '../test/sample';
import { fakeTauri } from '../test/tauri';
import { AddPage } from './AddPage';

let tauri: ReturnType<typeof fakeTauri>;
const onAdded = vi.fn();
const onCancel = vi.fn();

beforeEach(() => {
  tauri = fakeTauri();
  vi.clearAllMocks();
});

const page = (state: State = sample()) => <AddPage state={state} onAdded={onAdded} onCancel={onCancel} />;

const program = (title: string) => screen.getByRole<HTMLInputElement>('radio', { name: RegExp(`^${title}`) });
const file = () => screen.getByRole<HTMLInputElement>('textbox', { name: 'Not in the list?' });
const name = () => screen.getByRole<HTMLInputElement>('textbox', { name: 'Profile name' });
const add = () => screen.getByRole<HTMLButtonElement>('button', { name: /^Add/ });
const added = () => tauri.sent.filter(({ type }) => type === 'add');
const isPicked = () =>
  screen
    .getAllByRole<HTMLInputElement>('radio')
    .some(({ checked, name }) => checked && name === program('Elden Ring').name);

/** The state after a game was added. */
const withGame = (name: string, program: string) => {
  const state = sample();
  state.profiles.push({
    name: name as ProfileId,
    programs: [program as ProgramName],
    trigger: 'visible',
    looks: {},
  } satisfies Profile);
  return state;
};

test('asks for the open programs now and every two seconds, as long as it is open', () => {
  vi.useFakeTimers();
  const { unmount } = render(page());
  expect(tauri.sent).toEqual([{ type: 'programs' }]);
  act(() => vi.advanceTimersByTime(4000));
  expect(tauri.sent).toHaveLength(3);
  unmount();
  act(() => vi.advanceTimersByTime(4000));
  expect(tauri.sent).toHaveLength(3);
});

test('adds a program from the list, with brighter shadows to begin with', async () => {
  const { rerender } = render(page());
  expect(add().disabled).toBe(true);
  expect(add().textContent).toBe('Add ');
  expect(program('Brighter shadows').checked).toBe(true);

  await userEvent.click(program('Elden Ring'));
  expect(name().value).toBe('Elden Ring');
  expect(add().textContent).toBe('Add Elden Ring');
  await userEvent.click(program('More contrast'));
  await userEvent.click(add());
  expect(added()).toEqual([{ type: 'add', name: 'Elden Ring', program: 'eldenring.exe', look: 'More contrast' }]);
  expect(onAdded).not.toHaveBeenCalled();

  rerender(page(withGame('Elden Ring', 'eldenring.exe')));
  expect(onAdded).toHaveBeenCalledWith('Elden Ring');
});

test('keeps a name that the user typed', async () => {
  render(page());
  await userEvent.click(program('Elden Ring'));
  await userEvent.clear(name());
  expect(add().disabled).toBe(true);
  await userEvent.type(name(), 'My game');
  await userEvent.click(program('Discord'));
  expect(name().value).toBe('My game');
});

test('needs a program, not only a name', async () => {
  render(page());
  await userEvent.type(name(), 'My game');
  expect(add().disabled).toBe(true);
});

test('names the game after the next program again if the typed name is empty', async () => {
  render(page());
  await userEvent.click(program('Elden Ring'));
  await userEvent.clear(name());
  await userEvent.type(name(), ' ');
  expect(add().disabled).toBe(true);
  await userEvent.click(program('Discord'));
  expect(name().value).toBe('Discord');
});

test('takes the name of a program that is not in the list', async () => {
  const { rerender } = render(page());
  await userEvent.click(program('Elden Ring'));
  await userEvent.type(file(), ' Rust.EXE ');
  expect(isPicked()).toBe(false);
  expect(name().value).toBe('Rust');
  await userEvent.type(name(), ' at night ');
  await userEvent.keyboard('{Enter}');
  expect(added()).toEqual([{ type: 'add', name: 'Rust at night', program: 'Rust.EXE', look: 'Brighter shadows' }]);

  // The tray program writes the names its own way.
  rerender(page(withGame('Rust at night', 'rust.exe')));
  expect(onAdded).toHaveBeenCalledWith('Rust at night');
});

test('forgets the typed program when one of the list is picked', async () => {
  render(page());
  await userEvent.type(file(), 'rust.exe');
  await userEvent.click(program('Elden Ring'));
  expect(file().value).toBe('');
  expect(isPicked()).toBe(true);
  expect(name().value).toBe('Elden Ring');
});

test('takes a file’s name from Browse', async () => {
  render(page());
  await userEvent.click(program('Elden Ring'));
  await userEvent.upload(screen.getByLabelText('Browse'), new File([], 'DayZ_x64.exe'));
  expect(isPicked()).toBe(false);
  expect(file().value).toBe('DayZ_x64.exe');
  expect(name().value).toBe('DayZ_x64');
});

test('opens a profile that already had the program, also without its ending', async () => {
  render(page());
  await userEvent.type(file(), 'escapefromtarkov');
  await userEvent.clear(name());
  await userEvent.type(name(), TARKOV);
  await userEvent.click(add());
  expect(onAdded).toHaveBeenCalledWith(TARKOV);
});

test('waits for the program too if a profile with that name exists', async () => {
  render(page());
  await userEvent.type(file(), 'tarkov-test.exe');
  await userEvent.clear(name());
  await userEvent.type(name(), TARKOV);
  await userEvent.click(add());
  expect(onAdded).not.toHaveBeenCalled();
});

test('shows why the game was not added', async () => {
  const error = 'escapefromtarkov.exe already belongs to Escape from Tarkov.';
  const { rerender } = render(page());
  await userEvent.type(file(), 'escapefromtarkov.exe');
  await userEvent.click(add());
  expect(screen.queryByRole('alert')).toBeNull();
  rerender(page(sample({ error })));
  expect((await screen.findByRole('alert')).textContent).toBe(error);
});

test('does not show an error from before', () => {
  vi.useFakeTimers();
  const { rerender } = render(page(sample({ error: 'Enter a name.' })));
  expect(screen.queryByRole('alert')).toBeNull();
  fireEvent.change(file(), { target: { value: 'rust.exe' } });
  fireEvent.click(add());
  act(() => vi.advanceTimersByTime(499));
  expect(screen.queryByRole('alert')).toBeNull();

  rerender(page(sample({ error: 'Use at most 60 characters.' })));
  act(() => vi.advanceTimersByTime(0));
  expect(screen.getByRole('alert').textContent).toBe('Use at most 60 characters.');
});

test('shows the same error again if nothing else comes', () => {
  vi.useFakeTimers();
  render(page(sample({ error: 'Enter a name.' })));
  fireEvent.change(file(), { target: { value: 'rust.exe' } });
  fireEvent.click(add());
  act(() => vi.advanceTimersByTime(500));
  expect(screen.getByRole('alert').textContent).toBe('Enter a name.');
});

test('offers the looks of the first monitor that may be changed, or else of the first with looks', () => {
  const state = sample();
  const [asus, lenovo] = monitorsOf(state);
  const notes = () => screen.getByRole('radiogroup', { name: 'Starting look' }).textContent;
  const { rerender } = render(page(state));
  expect(notes()).toContain('sRGB mode');

  lenovo.allowed = true;
  asus.allowed = false;
  rerender(page(structuredClone(state)));
  expect(notes()).toContain('Graphics card gamma 1.20');

  lenovo.allowed = false;
  asus.looks = [];
  rerender(page(structuredClone(state)));
  expect(notes()).toContain('Graphics card gamma 1.20');

  rerender(page({ ...state, monitors: [] }));
  expect(screen.queryByRole('radiogroup', { name: 'Starting look' })).toBeNull();
});

test('can be cancelled', async () => {
  render(page());
  await userEvent.click(screen.getByRole('button', { name: 'Cancel' }));
  expect(onCancel).toHaveBeenCalledOnce();
  expect(added()).toEqual([]);
});
