// Runs every check that needs no monitor. Run: npm run check
// On GitHub it leaves out the tests that open Toneflip's window, and the Rust coverage, which counts them.
import { execFileSync, spawn } from 'node:child_process';
import { globSync, readFileSync } from 'node:fs';
import { delimiter, join } from 'node:path';
import { unknownLicences } from './check/licences.mjs';
import { asksForUserRights, brokenByTray, pressesKeys } from './check/promises.mjs';

const ROOT = join(import.meta.dirname, '..');
const env = {
  ...process.env,
  NO_COLOR: '1',
  CARGO_TERM_COLOR: 'never',
  PATH: [join(ROOT, 'node_modules', '.bin'), process.env.PATH].join(delimiter),
};
const onGitHub = process.env.GITHUB_ACTIONS === 'true';
let failed = false;

function report(name, start, problem, output = '') {
  failed ||= Boolean(problem);
  console.log(
    `${problem ? 'FAILED' : 'ok    '} ${((performance.now() - start) / 1000).toFixed(1).padStart(6)} s  ${name}`,
  );
  if (problem) console.log(`${output}\n${problem}\n`.trimStart());
}

/** Runs one command line. Its output is shown when it fails; lines that match `show` are always shown. */
const run = (name, command, { cwd = ROOT, show, settings = env } = {}) =>
  new Promise((done) => {
    const start = performance.now();
    const child = spawn(command, { cwd, env: settings, shell: true });
    let output = '';
    for (const stream of [child.stdout, child.stderr])
      stream.on('data', (data) => {
        output += data;
      });
    child.on('close', (code) => {
      report(name, start, code && `${command} ended with ${code}`, output);
      const lines = show && !code ? output.split(/\r?\n/).filter((line) => show.test(line)) : [];
      for (const line of lines) console.log(`                 ${line.trim()}`);
      done(!code);
    });
  });

/** Runs a check written in this file. It returns a list of problems. */
function look(name, check) {
  const start = performance.now();
  report(name, start, check().join('\n'));
}

/** Unit tests and the programs on a fake PC, counted together: every line of our own Rust code must have run. */
async function rust() {
  const notCounted = [
    'hardware/src/ddc.rs', // talks to the real monitors
    'hardware/src/displays.rs', // finds the real monitors
    'hardware/src/lib.rs', // puts the real hardware together
    'hardware/src/nvidia.rs', // talks to the real NVIDIA driver
    'hardware/src/ramps.rs', // changes the real graphics card's colours
    'hardware/src/sliders.rs', // looks up the NVIDIA sliders of the real monitors
    'hardware/src/windows.rs', // looks at the windows of the real desktop
    'hardware/tests/real.rs', // needs the real monitors
    'tray/src/real.rs', // starts the real program, which no test may do
    'tray/tests/real.rs', // needs the real monitors
  ];
  const ignored = `crates.(${notCounted.join('|').replaceAll(/[/.]/g, '.')})$`;
  const settings = { ...env, CARGO_TARGET_DIR: join(ROOT, 'target', 'coverage') };
  const lines = execFileSync('cargo', ['llvm-cov', 'show-env'], { env: settings, encoding: 'utf8', stdio: 'pipe' });
  for (const [, name, value] of lines.matchAll(/^(\w+)='?(.*?)'?$/gm)) settings[name] = value;
  const features = '--workspace --locked --features toneflip-window/release,toneflip/fake';
  return (
    // Our own programs from before a change would count too, with lines that are no longer there.
    (await run('Rust coverage: clean', 'cargo llvm-cov clean --workspace', { settings })) &&
    (await run('Rust tests', `cargo test ${features}`, { settings, show: /^test result: .* [1-9]\d* passed/ })) &&
    (await run('Test build', `cargo build ${features}`, { settings })) &&
    (await run('Both programs together', `node --test "e2e/${onGitHub ? 'tray' : '*'}.test.mjs"`, {
      settings,
      show: /^. (tests|pass) /,
    })) &&
    (onGitHub ||
      (await run(
        'Rust coverage',
        `cargo llvm-cov report --fail-under-lines 100 --show-missing-lines --ignore-filename-regex "${ignored}"`,
        { settings, show: /^TOTAL/ },
      )))
  );
}

function promises() {
  const release = (exe) => readFileSync(join(ROOT, 'target', 'release', exe));
  const [tray, window] = [release('toneflip.exe'), release('toneflip-window.exe')];
  const sources = globSync('window/{src,src-tauri/src,src-tauri/capabilities}/**/*.{ts,tsx,rs,json}', { cwd: ROOT });
  return [
    ...brokenByTray(tray).map((name) => `toneflip.exe contains ${name}`),
    ...(asksForUserRights(tray) ? [] : ['toneflip.exe does not ask for normal user rights']),
    ...(asksForUserRights(window) ? [] : ['toneflip-window.exe does not ask for normal user rights']),
    ...sources
      .filter((file) => pressesKeys(readFileSync(join(ROOT, file), 'utf8')))
      .map((file) => `${file} calls a function that can press a fake key`),
  ];
}

look('Licences of the interface libraries', () =>
  unknownLicences(JSON.parse(readFileSync(join(ROOT, 'package-lock.json')))),
);
const [built] = await Promise.all([
  run('Interface build', 'node scripts/build-interface.mjs'),
  run('Interface format and lints', 'biome ci .'),
  run('Interface types', 'tsc -p window'),
  run('Interface tests', 'vitest run --coverage', { cwd: join(ROOT, 'window'), show: /Tests |Lines / }),
  run('Interface libraries: known problems', 'npm audit'),
  run('Script tests', 'node --test "scripts/**/*.test.mjs" "installer/*.test.mjs"'),
  run('Rust format', 'cargo fmt --all --check'),
  run('Rust libraries: known problems, licences', 'cargo deny --all-features --log-level error check'),
]);
if (built) {
  const [released] = await Promise.all([
    run('Release build', 'cargo build --release --locked --workspace --features toneflip-window/release'),
    run('Rust lints', 'cargo clippy --workspace --all-targets --all-features --locked -- -D warnings'),
    run('Rust lints without the fake PC', 'cargo clippy -p toneflip --all-targets --locked -- -D warnings'),
    rust(),
  ]);
  if (released) look('Promises: hands off, offline, user rights, no fake keys', promises);
}
if (onGitHub)
  console.log('\nLeft out on GitHub: the tests of the window (e2e/programs.test.mjs) and the Rust coverage.');
console.log(failed ? '\nSome checks failed.' : '\nAll checks passed.');
process.exitCode = failed ? 1 : 0;
