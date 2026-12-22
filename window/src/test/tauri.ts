import { emit } from '@tauri-apps/api/event';
import { mockIPC, mockWindows } from '@tauri-apps/api/mocks';
import { act } from '@testing-library/react';
import type { Command, State } from '../protocol';

/** Stands for Tauri and the tray program. What the page asks for is written down in `sent` and `calls`. */
export function fakeTauri(label: 'main' | 'panel' = 'main') {
  const sent: Command[] = [];
  const calls: [name: string, args: unknown][] = [];
  mockWindows(label);
  mockIPC(
    (name, args) => {
      if (name === 'send') sent.push(JSON.parse((args as { message: string }).message));
      else calls.push([name, args]);
    },
    { shouldMockEvents: true },
  );
  return { sent, calls, tell: (state: State) => act(() => emit('state', state)) };
}
