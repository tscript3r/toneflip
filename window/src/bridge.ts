// The only file that talks to Tauri.
import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import { getCurrentWindow } from '@tauri-apps/api/window';
import type { Command, State } from './protocol';

export const send = (command: Command) => invoke('send', { message: JSON.stringify(command) });

/** Calls `show` with every state from now on. The result ends that. */
export const onState = (show: (state: State) => void) => listen<State>('state', ({ payload }) => show(payload));

type Target = 'nvidia-panel' | 'display-settings' | 'folder' | 'licences' | 'report';

export const open = (target: Target, file?: string) => invoke('open', { target, file });

/** The page is on the screen, so its hidden window can be shown. The tray panel gets this height. */
export const appear = (height: number) => invoke('appear', { height });

export const isPanel = () => getCurrentWindow().label === 'panel';
export const minimise = () => getCurrentWindow().minimize();
export const maximise = () => getCurrentWindow().toggleMaximize();
export const close = () => getCurrentWindow().close();
