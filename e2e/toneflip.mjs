// Starts the real programs with a throwaway profile folder and connects to their window.
import { spawn } from 'node:child_process';
import { once } from 'node:events';
import { existsSync, mkdtempSync, readFileSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { createInterface } from 'node:readline';
import { chromium } from 'playwright-core';

const PROGRAMS = join(process.env.CARGO_TARGET_DIR ?? join(import.meta.dirname, '..', 'target'), 'debug');

/** Waits until `check` gives something, asking 20 times a second. */
export async function until(what, check, seconds = 15) {
  for (let tries = seconds * 20; tries > 0; tries--) {
    const found = await check();
    if (found) return found;
    await new Promise((done) => setTimeout(done, 50));
  }
  throw new Error(`Waited ${seconds} s for: ${what}`);
}

/** Starts one of the programs. `t` is the test, which removes everything when it ends. */
export function start(t, name, args = []) {
  const folder = mkdtempSync(join(tmpdir(), 'toneflip-'));
  const webview = join(folder, 'webview');
  const program = spawn(join(PROGRAMS, `${name}.exe`), args, {
    env: {
      ...process.env,
      APPDATA: folder,
      WEBVIEW2_USER_DATA_FOLDER: webview,
      WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS: '--remote-debugging-port=0',
    },
    stdio: ['pipe', 'pipe', 'inherit'],
  });
  const ended = once(program, 'exit').then(([code]) => code);
  const messages = [];
  createInterface({ input: program.stdout }).on('line', (line) => messages.push(JSON.parse(line)));
  t.after(async () => {
    program.kill();
    await ended;
    rmSync(folder, { recursive: true, force: true, maxRetries: 20, retryDelay: 100 });
  });
  const port = join(webview, 'EBWebView', 'DevToolsActivePort');
  return {
    program,
    ended,
    messages,
    async page() {
      await until('the window', () => existsSync(port) && readFileSync(port, 'utf8').includes('\n'));
      const browser = await chromium.connectOverCDP(`http://127.0.0.1:${readFileSync(port, 'utf8').split('\n')[0]}`);
      return until('the page', () => browser.contexts()[0].pages()[0]);
    },
  };
}
