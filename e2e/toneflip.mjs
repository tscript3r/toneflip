// Starts the real programs on a fake PC: with monitors, windows, profiles and registry keys that only one test has.
import assert from 'node:assert/strict';
import { execFile, spawn } from 'node:child_process';
import { once } from 'node:events';
import { existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { createServer } from 'node:net';
import { tmpdir } from 'node:os';
import { basename, join, resolve } from 'node:path';
import { createInterface } from 'node:readline';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { StandInWindow, standIn, tellGame } from './stand-ins.mjs';
import { until } from './until.mjs';

export const TRAY = resolve(import.meta.dirname, '..', process.env.CARGO_TARGET_DIR ?? 'target', 'debug/toneflip.exe');

/** Windows' numbers for the messages that the tray program listens to. */
export const MESSAGE = {
  close: 0x10,
  queryEndSession: 0x11,
  endSession: 0x16,
  settingChange: 0x1a,
  displayChange: 0x7e,
  power: 0x218,
  icon: 0x8000,
};

/** A desk with two monitors: the ASUS on the left and the Lenovo, which has no description file. */
export const DESK = JSON.parse(readFileSync(join(import.meta.dirname, 'desk.json'), 'utf8'));

/** `t` is the test. When it ends, nothing of this PC is left. */
export class FakePc {
  #turn = 0;
  /** How many looks at the windows there have been, and the turn that the last one saw. */
  #looks = 0;
  #seen = 0;
  #checked = 0;
  #programs = [];
  #opened = 0;
  /** The stand-in window programs that the tray program has started. */
  windows = [];

  /** `realWindow`: a window opens on the screen. Without it, the test plays the window program. */
  constructor(t, { profiles, monitors = DESK.monitors, windows = [], realWindow = false } = {}) {
    this.folder = mkdtempSync(join(tmpdir(), 'toneflip-'));
    this.name = `Toneflip-test-${basename(this.folder)}`;
    this.world = { monitors, windows };
    if (profiles) {
      mkdirSync(this.file(''));
      writeFileSync(this.file('profiles.toml'), profiles);
    }
    const server = createServer((socket) => this.windows.push(new StandInWindow(socket)));
    server.listen(`\\\\.\\pipe\\${basename(this.folder)}`);
    this.env = {
      ...process.env,
      APPDATA: this.folder,
      TONEFLIP_FAKE: this.folder,
      ...(realWindow ? {} : { TONEFLIP_FAKE_WINDOW: standIn('stand-in-window') }),
      WEBVIEW2_USER_DATA_FOLDER: join(this.folder, 'webview'),
      // The window looks for a newer version. In a test it must not reach GitHub.
      WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS:
        '--remote-debugging-port=0 --host-resolver-rules="MAP api.github.com ~NOTFOUND"',
    };
    t.after(async () => {
      for (const window of this.windows) window.socket.destroy();
      server.close();
      await this.quit();
      await this.registry('delete', '', '/f');
      rmSync(this.folder, { recursive: true, force: true, maxRetries: 20, retryDelay: 100 });
    });
  }

  /** A file in Toneflip's own folder. */
  file(name) {
    return join(this.folder, 'Toneflip', name);
  }

  read(name) {
    return readFileSync(this.file(name), 'utf8');
  }

  /** Starts the tray program, and waits until it has looked at the windows. */
  async start(...args) {
    this.#write(this.world);
    const looks = this.#looks;
    const program = this.launch(...args);
    await until('the first look', () => this.#looks > looks || program.exitCode !== null);
    return program;
  }

  /** Only starts the program file. */
  launch(...args) {
    const program = spawn(TRAY, args, { env: this.env, stdio: ['ignore', 'pipe', 'inherit'] });
    createInterface({ input: program.stdout }).on('line', (turn) => {
      this.#looks++;
      this.#seen = Number(turn);
    });
    program.ended = once(program, 'exit').then(([code]) => code);
    this.#programs.push(program);
    return program;
  }

  #running() {
    return this.#programs.filter((program) => program.exitCode === null);
  }

  /** The exit code of the tray program, once it has ended. */
  ended() {
    return until('the end of the tray program', () => !this.#running().length).then(() => this.#programs[0].exitCode);
  }

  /** Ends the tray program as an installer does, if it is still running. */
  async quit() {
    if (this.#running().length) await this.post(MESSAGE.close);
    await this.ended().catch(() => this.#running().forEach((program) => void program.kill()));
  }

  /** Waits for this many more looks at the windows. */
  looks(count) {
    const end = this.#looks + count;
    return until(`${count} looks`, () => this.#looks >= end);
  }

  #write(world) {
    writeFileSync(join(this.folder, 'world.json'), JSON.stringify({ turn: ++this.#turn, ...world }));
  }

  /** Changes `windows` or `monitors`, and waits until the tray program has seen it. */
  async change(part) {
    Object.assign(this.world, part);
    this.#write(part);
    await until('a look at the change', () => this.#seen >= this.#turn);
  }

  /** How many bytes the tray program has for itself. */
  async memory() {
    const question = `(Get-Process -Id ${this.#running()[0].pid}).PrivateMemorySize64`;
    const { stdout } = await promisify(execFile)('powershell.exe', ['-NoProfile', '-Command', question]);
    return Number(stdout);
  }

  /** Everything that was sent to the monitors and the graphics card. */
  log() {
    const file = join(this.folder, 'writes.log');
    return existsSync(file) ? readFileSync(file, 'utf8').split('\n').slice(0, -1) : [];
  }

  /** Checks that this and nothing else was sent since the last check. */
  async sent(...expected) {
    const news = () => this.log().slice(this.#checked);
    await until('the monitors', () => news().length >= expected.length, 5).catch(() => {});
    await this.looks(5);
    assert.deepEqual(news(), expected);
    this.#checked += expected.length;
  }

  /** The next stand-in window program that the tray program has started or will start. */
  window() {
    const next = this.#opened++;
    return until('the window program', () => this.windows[next]);
  }

  /**
   * The page in the real window. The browser behind it can be another one than at the last call.
   * The first start of a new program file can take many seconds, because Windows' virus scanner looks at it first.
   */
  page() {
    const file = join(this.env.WEBVIEW2_USER_DATA_FOLDER, 'EBWebView', 'DevToolsActivePort');
    return until(
      'the page',
      async () => {
        const port = existsSync(file) && readFileSync(file, 'utf8').match(/^\d+(?=\n)/);
        if (!port) return;
        const browser = await chromium.connectOverCDP(`http://127.0.0.1:${port}`).catch(() => undefined);
        return browser?.contexts()[0]?.pages()[0];
      },
      60,
    );
  }

  /** Sends a message to the hidden window. `send` waits until it has been dealt with. */
  post(message, wParam = 0, lParam = 0) {
    return tellGame(`post ${this.name} ${message} ${wParam} ${lParam}`);
  }

  send(message, wParam = 0, lParam = 0) {
    return tellGame(`send ${this.name} ${message} ${wParam} ${lParam}`);
  }

  /** Runs `reg.exe` with one of this PC's own keys. Returns what it says, or nothing if it fails. */
  async registry(action, key, ...args) {
    const path = [`HKCU\\Software\\${this.name}`, key].filter(Boolean).join('\\');
    const answer = await promisify(execFile)('reg.exe', [action, path, ...args]).catch(() => undefined);
    return answer?.stdout;
  }

  /** The command that Windows runs when the user signs in. */
  async autostart() {
    const answer = await this.registry('query', 'Run', '/v', 'Toneflip');
    return answer?.match(/REG_SZ\s+(.*?)\r?\n/)[1];
  }
}
