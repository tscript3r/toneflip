// The C# programs that stand in for a game and for the window program. Windows itself has the compiler for them.
import { execFileSync, spawn } from 'node:child_process';
import { once } from 'node:events';
import { existsSync, mkdirSync, renameSync, rmSync, statSync } from 'node:fs';
import { join } from 'node:path';
import { createInterface } from 'node:readline';
import { after } from 'node:test';
import { until } from './until.mjs';

const FOLDER = join(import.meta.dirname, '..', 'target', 'stand-in');
const COMPILER = 'C:\\Windows\\Microsoft.NET\\Framework64\\v4.0.30319\\csc.exe';

/** The program made from `<name>.cs`. It is compiled if it is missing or older. */
export function standIn(name) {
  const [source, program] = [join(import.meta.dirname, `${name}.cs`), join(FOLDER, `${name}.exe`)];
  if (existsSync(program) && statSync(program).mtimeMs > statSync(source).mtimeMs) return program;
  mkdirSync(FOLDER, { recursive: true });
  const fresh = join(FOLDER, `${name}-${process.pid}.exe`);
  execFileSync(COMPILER, ['/nologo', '/target:winexe', `/out:${fresh}`, source], { stdio: 'inherit' });
  try {
    renameSync(fresh, program);
  } catch {
    rmSync(fresh); // Another test file has done the same just now, and its program is running.
  }
  return program;
}

let game;
const waiting = [];

/** Gives the stand-in game one command, and returns its answer. All tests of a file share one game. */
export function tellGame(command) {
  if (!game) {
    game = spawn(standIn('stand-in-game'), { stdio: ['pipe', 'pipe', 'inherit'] });
    createInterface({ input: game.stdout }).on('line', (answer) => waiting.shift()(answer));
  }
  game.stdin.write(`${command}\n`);
  return new Promise((done) => waiting.push(done));
}

after(() => game?.stdin.end());

/** The test's end of a stand-in window program. */
export class StandInWindow {
  /** Everything that the tray program has said. */
  orders = [];

  constructor(socket) {
    this.socket = socket;
    this.ended = once(socket, 'close');
    createInterface({ input: socket }).on('line', (line) => this.orders.push(JSON.parse(line)));
    socket.on('error', () => {}); // The program can end while it is told something.
  }

  say(...commands) {
    this.socket.write(commands.map((command) => `${JSON.stringify(command)}\n`).join(''));
  }

  /** Waits for a state like this, and returns it. */
  state(isRight) {
    const last = () => this.orders.findLast((order) => order.type === 'state')?.state;
    return until(`a state with ${isRight}`, () => last() && isRight(last()) && last()).catch((error) => {
      throw new Error(`${error.message}\nThe last one: ${JSON.stringify(last())}`);
    });
  }
}
