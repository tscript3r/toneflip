// The promises that can be read off the finished programs and the window's source.

/** Functions that open, read or hook another program, press keys or move the mouse. */
const HANDS_OFF = [
  'OpenProcess',
  'ReadProcessMemory',
  'WriteProcessMemory',
  'CreateRemoteThread',
  'SetWindowsHookEx',
  'SetWinEventHook',
  'SendInput',
  'keybd_event',
  'mouse_event',
];
/** What a program needs to go online. */
const NETWORK = ['ws2_32', 'winhttp', 'wininet', 'urlmon', 'WSAStartup'];
/** Only test builds have the fake hardware. */
const FAKES = ['TONEFLIP_FAKE'];

const has = (exe, name) =>
  exe.includes(name) || exe.includes(name.toUpperCase()) || exe.includes(Buffer.from(name, 'utf16le'));

/** Names in the tray program that must not be there. */
export const brokenByTray = (exe) => [...HANDS_OFF, ...NETWORK, ...FAKES].filter((name) => has(exe, name));

/** Whether a program asks for normal user rights and nothing more. */
export const asksForUserRights = (exe) =>
  exe.includes('level="asInvoker"') && !exe.includes('requireAdministrator') && !exe.includes('highestAvailable');

/** Calls in the window's source that end in Tauri's fake key press: focusing, or creating a fullscreen window. */
export const pressesKeys = (source) => /set_?focus\b|set-focus|fullscreen/i.test(source);
