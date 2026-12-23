// The tray program on a fake PC. The test plays the window program, so nothing opens on the screen.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { mkdir, rmdir } from 'node:fs/promises';
import { join } from 'node:path';
import { describe, test } from 'node:test';
import { DESK, FakePc, MESSAGE, TRAY } from './toneflip.mjs';
import { until } from './until.mjs';

const [asus, lenovo] = DESK.monitors;
const GAME = { id: 1, screen: asus.connected.screen, class: 'Game', title: 'Hunt', program: 'HuntGame.exe' };
const CHAT = { id: 2, screen: lenovo.connected.screen, class: 'Chat', title: 'Discord', program: 'Discord.exe' };

/** Hunt has mode FPS, gamma 1.8 and brightness 90. */
const HUNT = `
[[games]]
name = "Hunt"
programs = ["HuntGame.exe"]
monitors.AUS1B5E = { mode = 7, settings = { gamma = 80, brightness = 90 } }
`;
const TO_HUNT = ['1 DC=7', '1 72=80', '1 10=90'];
const TO_DESKTOP = ['1 DC=10'];

/** The ASUS with the picture of the game. It misses the next command, so the way back takes a moment. */
const SLOW = [{ ...asus, mode: 7, loses: 1 }, lenovo];
const SLOWLY_BACK = [...TO_HUNT, ...TO_DESKTOP, ...TO_DESKTOP];

/** An ASUS that Toneflip has no description file for. Its maker's table fits. */
const UNTESTED = {
  ...asus,
  connected: {
    ...asus.connected,
    screen: asus.connected.screen.replace('AUS1B5E', 'AUS0001'),
    model: 'AUS0001',
    name: 'XG27AQ',
  },
  capabilities: readFileSync(join(import.meta.dirname, '../monitors/captured/asus-xg27acmg.txt'), 'utf8'),
};

const ENTRY = `"${TRAY}" --background`;
const [LEFT_CLICK, ENTER_KEY, RIGHT_CLICK, DOUBLE_CLICK] = [0x400, 0x401, 0x7b, 0x203];

/** A click on the tray icon, as the taskbar reports it. */
const click = (pc, kind, x, y) => pc.post(MESSAGE.icon, ((y & 0xffff) << 16) | (x & 0xffff), (1 << 16) | kind);

/** A fake PC on which the game is in front and has its picture. */
async function playing(t, ...args) {
  const pc = new FakePc(t, { profiles: HUNT });
  await pc.start(...args);
  await pc.change({ windows: [[GAME, true]] });
  await pc.sent(...TO_HUNT);
  return pc;
}

/** The window program of a tray program that was started by hand, with a page that has loaded. */
async function openWindow(pc) {
  const window = await pc.window();
  window.say({ type: 'ready' });
  return window;
}

describe('the tray program', { concurrency: true, timeout: 60_000 }, () => {
  const ways = {
    'hidden or minimised': [
      [CHAT, true],
      [GAME, false],
    ],
    'on the other monitor': [[{ ...GAME, screen: CHAT.screen }, true]],
    closed: [[CHAT, true]],
  };
  for (const [way, windows] of Object.entries(ways))
    test(`a game has its picture until it is ${way}`, async (t) => {
      const pc = await playing(t, '--background');
      await pc.change({
        windows: [
          [CHAT, true],
          [GAME, true],
        ],
      });
      await pc.sent(); // The game is still visible behind a click on the other monitor.
      await pc.change({ windows });
      await pc.sent(...TO_DESKTOP);
      await pc.change({ windows: [[GAME, true]] });
      await pc.sent('1 DC=7');
    });

  test('a profile can stay on until its program ends', async (t) => {
    const pc = await playing(t);
    const window = await openWindow(pc);
    window.say({ type: 'trigger', profile: 'Hunt', trigger: 'running' });
    await window.state((state) => state.reason === 'running');
    await pc.change({
      windows: [
        [{ ...CHAT, screen: GAME.screen }, true],
        [GAME, false],
      ],
    });
    await pc.looks(20);
    await pc.sent();
    await pc.change({ windows: [[CHAT, true]] });
    await pc.sent(...TO_DESKTOP);
    assert.match(pc.read('profiles.toml'), /^trigger = "running"$/m);
  });

  test('nothing is sent while you play', async (t) => {
    const pc = await playing(t, '--background');
    await pc.looks(50);
    await pc.sent();
  });

  test('200 switches later it needs less than 10 MB of memory', async (t) => {
    const pc = await playing(t, '--background');
    for (let round = 0; round < 100; round++) {
      for (const isVisible of [false, true]) {
        await pc.change({ windows: [[GAME, isVisible]] });
        await pc.looks(1); // A change must hold for two looks.
      }
    }
    await pc.sent(...Array(100).fill(['1 DC=10', '1 DC=7']).flat());
    const megabytes = (await pc.memory()) / 1024 ** 2;
    t.diagnostic(`${megabytes.toFixed(1)} MB`);
    assert.ok(megabytes < 10);
  });

  test('a game that is visible at the start gets its picture at once', async (t) => {
    // As after a crash: the monitor still has the picture of the game. Going to the Desktop first would be two switches.
    const profiles = `${HUNT}
      [desktop.AUS1B5E]
      mode = 10
      [monitors.AUS1B5E]
      allowed = true
      used = true`;
    const levels = { ...asus.levels, 7: { ...asus.levels[7], 114: 80, 16: 90 } }; // The codes of gamma and brightness.
    const pc = new FakePc(t, { profiles, monitors: [{ ...asus, mode: 7, levels }, lenovo], windows: [[GAME, true]] });
    await pc.start();
    const window = await openWindow(pc);
    await window.state((state) => state.active === 'Hunt' && state.monitors.length === 2);
    await pc.sent();
  });

  test('quitting brings the Desktop profile back', async (t) => {
    const pc = await playing(t);
    const window = await openWindow(pc);
    await pc.change({ monitors: SLOW });
    window.say({ type: 'theme', theme: 'dark' }, { type: 'quit' });
    assert.equal(await pc.ended(), 0);
    assert.deepEqual(pc.log(), SLOWLY_BACK);
    assert.match(pc.read('profiles.toml'), /theme = "dark"/, 'the last change is saved');
    await window.ended;
  });

  test('so does closing it from outside, as an installer does', async (t) => {
    const pc = await playing(t, '--background');
    await pc.change({ monitors: SLOW });
    await pc.post(MESSAGE.close);
    assert.equal(await pc.ended(), 0);
    assert.deepEqual(pc.log(), SLOWLY_BACK);
  });

  test('so does signing out, before Windows gets its answer', async (t) => {
    const pc = await playing(t, '--background');
    assert.equal(await pc.send(MESSAGE.queryEndSession), '1');
    await pc.send(MESSAGE.endSession, 0); // Another program has said no.
    await pc.sent();
    await pc.change({ monitors: SLOW });
    await pc.send(MESSAGE.endSession, 1);
    assert.deepEqual(pc.log(), SLOWLY_BACK);
    assert.equal(await pc.ended(), 0);
  });

  test('after sleep and with a new cable, the right picture comes back', async (t) => {
    const pc = await playing(t);
    const window = await openWindow(pc);
    await pc.change({ monitors: [{ ...asus, mode: 4 }, lenovo] });
    await pc.sent();
    const PBT_APMSUSPEND = 4;
    await pc.post(MESSAGE.power, PBT_APMSUSPEND);
    await pc.sent();
    const PBT_APMRESUMEAUTOMATIC = 18;
    await pc.post(MESSAGE.power, PBT_APMRESUMEAUTOMATIC);
    await pc.sent(...TO_HUNT);

    await pc.change({ monitors: [lenovo] });
    await pc.post(MESSAGE.displayChange);
    await window.state((state) => state.monitors.length === 1);
    await pc.change({ monitors: [asus, lenovo] });
    await pc.post(MESSAGE.displayChange);
    await pc.sent(...TO_HUNT);
  });

  test('a second start only opens the window of the first', async (t) => {
    const pc = new FakePc(t);
    await pc.start('--background');
    assert.equal(await pc.launch('--background').ended, 0);
    await pc.looks(5);
    assert.equal(pc.windows.length, 0);
    assert.equal(await pc.launch().ended, 0);
    const window = await pc.window();
    await until('the first order', () => window.orders.length === 1);
    assert.equal(await pc.launch().ended, 0);
    await until('the second order', () => window.orders.length === 2);
    assert.deepEqual(window.orders, [{ type: 'open' }, { type: 'open' }]);
    assert.equal(pc.windows.length, 1);
  });

  test('two starts at the same moment are one Toneflip with an open window', async (t) => {
    const pc = new FakePc(t);
    const starts = [pc.launch(), pc.launch()];
    assert.equal(await Promise.race(starts.map((start) => start.ended)), 0);
    const window = await pc.window();
    await until('both orders', () => window.orders.length === 2);
    assert.equal(starts.filter((start) => start.exitCode === null).length, 1);
  });

  test('only the first start turns autostart on', async (t) => {
    const pc = new FakePc(t, { monitors: [] }); // So nothing but the start itself writes a config file.
    await pc.start('--background');
    assert.equal(await pc.autostart(), ENTRY);
    await pc.quit();

    await pc.registry('add', 'Run', '/v', 'Toneflip', '/d', 'C:\\old\\toneflip.exe --background', '/f');
    await pc.start('--background');
    assert.equal(await pc.autostart(), ENTRY, 'it points to this file again');
    await pc.quit();

    await pc.registry('delete', 'Run', '/v', 'Toneflip', '/f');
    await pc.start();
    const window = await openWindow(pc);
    await window.state((state) => !state.autostart);
    assert.equal(await pc.autostart(), undefined, 'the user has turned it off');
    window.say({ type: 'autostart', on: true });
    await window.state((state) => state.autostart);
    assert.equal(await pc.autostart(), ENTRY);
    window.say({ type: 'autostart', on: false });
    await window.state((state) => !state.autostart);
    assert.equal(await pc.autostart(), undefined);
  });

  test("Windows' own switch for autostart counts too", async (t) => {
    const pc = new FakePc(t);
    await pc.start('--background');
    const approved = ['StartupApproved\\Run', '/v', 'Toneflip'];
    await pc.registry('add', ...approved, '/t', 'REG_BINARY', '/d', '030000000000000000000000', '/f');
    await pc.launch().ended;
    const window = await openWindow(pc);
    await window.state((state) => !state.autostart);
    await pc.quit();
    await pc.start();
    await (await openWindow(pc)).state((state) => !state.autostart);
    assert.match(await pc.registry('query', ...approved), /REG_BINARY\s+03/, 'a start changes nothing about it');
    pc.windows[1].say({ type: 'autostart', on: true });
    await pc.windows[1].state((state) => state.autostart);
    assert.equal(await pc.registry('query', ...approved), undefined);
  });

  test('a broken config file is kept', async (t) => {
    const pc = new FakePc(t, { profiles: 'games = 3', monitors: [] });
    await pc.start();
    const window = await openWindow(pc);
    const { problems } = await window.state((state) => state.problems.length);
    assert.deepEqual(problems, [{ type: 'broken-config', kept: pc.file('profiles.broken-1.toml') }]);
    assert.equal(pc.read('profiles.broken-1.toml'), 'games = 3');
    await pc.quit();
    await pc.start('--background');
    assert.equal(await pc.autostart(), undefined, 'neither of these was the first start');
  });

  test('a config that can not be saved is a problem until it can', async (t) => {
    const pc = new FakePc(t);
    const inTheWay = pc.file('profiles.toml.new'); // Toneflip first writes its config into this file.
    await mkdir(inTheWay, { recursive: true });
    await pc.start();
    const window = await openWindow(pc);
    await window.state((state) => state.monitors.length === 2 && state.problems[0]?.type === 'not-saved');
    await rmdir(inTheWay);
    await window.state((state) => state.problems.length === 0);
    assert.match(pc.read('profiles.toml'), /\[desktop.AUS1B5E\]/);
  });

  test('a monitor report is a text file', async (t) => {
    const pc = new FakePc(t);
    await pc.start();
    const window = await openWindow(pc);
    await window.state((state) => state.monitors.length === 2);
    const inTheWay = pc.file('reports/LEN61F0.txt');
    await mkdir(inTheWay, { recursive: true });
    window.say({ type: 'report', screen: CHAT.screen }, { type: 'report', screen: GAME.screen });
    const first = await window.state((state) => state.monitors[0].report);
    assert.deepEqual([first.monitors[0].report, first.monitors[1].report], ['AUS1B5E.txt', null]);

    await rmdir(inTheWay);
    window.say({ type: 'report', screen: CHAT.screen });
    const { monitors } = await window.state((state) => state.monitors[1].report);
    assert.equal(monitors[1].report, 'LEN61F0.txt');
    assert.match(pc.read('reports/LEN61F0.txt'), /Hardware code: LEN61F0/);
  });

  test('a monitor that the user has tested keeps its full support', async (t) => {
    const pc = new FakePc(t, { monitors: [UNTESTED] });
    await pc.start();
    let window = await openWindow(pc);
    await window.state((state) => state.monitors[0]?.support === 'untested');
    window.say({ type: 'test', screen: UNTESTED.connected.screen });
    const { monitors } = await window.state((state) => state.monitors[0].test?.step === 'naming');
    const names = monitors[0].test.modes.map(({ name }) => name.toUpperCase());

    const inTheWay = pc.file('monitors/AUS0001.toml');
    await mkdir(inTheWay, { recursive: true });
    window.say({ type: 'name-modes', names }, { type: 'show-mode', level: 7 });
    await pc.looks(5);
    await rmdir(inTheWay);
    window.say({ type: 'name-modes', names });
    const isMeasured = (state) =>
      state.monitors[0]?.support === 'measured' && state.monitors[0].modes[0].name === 'CINEMA';
    await window.state(isMeasured);
    assert.match(pc.read('monitors/AUS0001.toml'), /^model = "AUS0001"$/m);

    await pc.quit();
    assert.equal(pc.log().at(-1), '1 DC=10', 'the mode that was shown last does not stay');
    await pc.start();
    window = await openWindow(pc);
    await window.state(isMeasured);
  });

  test('quitting ends the test of a monitor and puts everything back', async (t) => {
    // A monitor that is busy after each command makes the test long enough to quit in the middle of it.
    for (const [step, busy] of [
      ['running', 1],
      ['naming', 0],
    ]) {
      const pc = new FakePc(t, { monitors: [{ ...UNTESTED, busy_after_write: busy }] });
      await pc.start();
      const window = await openWindow(pc);
      await window.state((state) => state.monitors[0]?.support === 'untested');
      window.say({ type: 'test', screen: UNTESTED.connected.screen });
      await window.state((state) => state.monitors[0].test?.step === step);
      if (step === 'naming') window.say({ type: 'show-mode', level: 7 });
      await pc.looks(2);
      await pc.quit();
      const last = new Map(pc.log().map((write) => write.split('=')));
      assert.equal(last.get('1 DC'), '10');
    }
  });

  test('the window can ask which programs are open', async (t) => {
    const pc = await playing(t);
    const window = await openWindow(pc);
    window.say({ type: 'programs' });
    const { programs } = await window.state((state) => state.programs.length);
    assert.deepEqual(programs, [{ program: GAME.program, title: GAME.title }]);
  });

  test('the window gets the state when a page has loaded, and only when it is new', async (t) => {
    const pc = await playing(t);
    const window = await pc.window();
    await pc.looks(5);
    assert.deepEqual(window.orders, [{ type: 'open' }]);

    window.socket.write('no command\n{"type":"unknown"}\n\xff\n', 'latin1');
    window.say({ type: 'ready' });
    const first = await window.state((state) => state.active === 'Hunt');
    await pc.looks(10);
    assert.equal(window.orders.length, 2);
    window.say({ type: 'ready' });
    await until('the state for a second page', () => window.orders.length === 3);
    assert.deepEqual(window.orders[2].state, first);
    window.say({ type: 'open-window' });
    await until('the order', () => window.orders.length === 4);
    assert.deepEqual(window.orders[3], { type: 'open' });
    await pc.sent();
  });

  test('a window program that crashes takes "Show it now" with it, and the next click starts another', async (t) => {
    const pc = new FakePc(t, { profiles: HUNT });
    await pc.start();
    const window = await openWindow(pc);
    window.say({ type: 'show', profile: 'Hunt' });
    await pc.sent(...TO_HUNT);
    window.socket.destroy();
    await pc.sent(...TO_DESKTOP);
    await click(pc, LEFT_CLICK, 5, 6);
    const next = await pc.window();
    await until('its order', () => next.orders.length);
    assert.deepEqual(next.orders, [{ type: 'panel', x: 5, y: 6 }]);
  });

  test('a window program without a window ends, unless another order is on its way', async (t) => {
    const pc = new FakePc(t, { profiles: HUNT });
    pc.env.STAND_IN_END = '400'; // The next one is already running when the first one ends.
    await pc.start();
    const window = await openWindow(pc);
    window.say({ type: 'show', profile: 'Hunt' });
    await pc.sent(...TO_HUNT);
    const orders = () => window.orders.filter(({ type }) => type === 'open').length;
    await pc.launch().ended;
    await until('the second order', () => orders() === 2);
    window.say({ type: 'closed', orders: 1 });
    await pc.sent();
    window.say({ type: 'closed', orders: 2 }, { type: 'open-window' }); // The second one comes too late.
    await pc.sent(...TO_DESKTOP);
    assert.equal(orders(), 2);

    await pc.launch().ended;
    const next = await openWindow(pc);
    await window.ended;
    await pc.looks(5);
    await pc.launch().ended;
    await until('the order', () => next.orders.filter(({ type }) => type === 'open').length === 2);
    assert.equal(pc.windows.length, 2);
  });

  test('a window program that hangs holds nothing up', async (t) => {
    const pc = new FakePc(t, { profiles: HUNT });
    await pc.start();
    const window = await openWindow(pc);
    await window.state((state) => state.monitors.length === 2);
    window.socket.pause();
    for (let page = 0; page < 100; page++) window.say({ type: 'ready' }); // More than the pipes can hold.
    await pc.change({ windows: [[GAME, true]] });
    await pc.sent(...TO_HUNT);
    await pc.post(MESSAGE.close);
    await click(pc, LEFT_CLICK, 5, 6); // Too late.
    assert.equal(await pc.ended(), 0);
    assert.deepEqual(pc.log(), [...TO_HUNT, ...TO_DESKTOP]);
  });

  test('without the window program, everything else works', async (t) => {
    const pc = new FakePc(t, { profiles: HUNT });
    pc.env.TONEFLIP_FAKE_WINDOW = pc.file('missing.exe');
    await pc.start();
    await click(pc, LEFT_CLICK, 5, 6);
    await pc.change({ windows: [[GAME, true]] });
    await pc.sent(...TO_HUNT);
  });

  test('a click on the tray icon opens the panel there', async (t) => {
    const pc = new FakePc(t);
    await pc.start('--background');
    const MOUSE_MOVE = 0x200;
    await click(pc, MOUSE_MOVE, 1, 1);
    await click(pc, LEFT_CLICK, 2400, 1420);
    await click(pc, LEFT_CLICK, 2400, 1420); // Reported twice, it must not close it again.
    const window = await pc.window();
    await pc.looks(5);
    const orders = [{ type: 'panel', x: 2400, y: 1420 }];
    assert.deepEqual(window.orders, orders);

    for (const [kind, x, y] of [
      [RIGHT_CLICK, -300, 1060],
      [ENTER_KEY, 2400, -20],
    ]) {
      // Until the double-click time is over, a click does not count.
      await until('the next order', async () => {
        if (window.orders.length > orders.length) return true;
        await click(pc, kind, x, y);
      });
      orders.push({ type: 'panel', x, y });
      assert.deepEqual(window.orders, orders);
    }
  });

  test('a double click on the tray icon opens the window', async (t) => {
    const pc = new FakePc(t);
    await pc.start('--background');
    await click(pc, LEFT_CLICK, 2400, 1420);
    await pc.looks(25);
    await click(pc, DOUBLE_CLICK, 2400, 1420);
    // The second click ends when the time since the first one is over. It must not open the panel again. The pause is short,
    // because on a busy PC it must still end before the time since the double click is over.
    await pc.looks(5);
    await click(pc, LEFT_CLICK, 2400, 1420);
    const window = await pc.window();
    await pc.looks(5);
    assert.deepEqual(window.orders, [{ type: 'panel', x: 2400, y: 1420 }, { type: 'open' }]);
  });

  test('a new taskbar or theme disturbs nothing', async (t) => {
    const pc = await playing(t, '--background');
    assert.equal(await pc.post('TaskbarCreated'), 'ok');
    assert.equal(await pc.send(MESSAGE.settingChange), '0');
    await pc.sent();
    await pc.change({ windows: [] });
    await pc.sent(...TO_DESKTOP);
    await click(pc, LEFT_CLICK, 5, 6);
    await pc.window();
  });

  test('a test run that is interrupted leaves no program behind', async (t) => {
    const pc = new FakePc(t);
    const program = await pc.start('--background');
    program.stdout.destroy();
    assert.equal(await pc.ended(), 0);
  });
});
