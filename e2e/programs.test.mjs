// Clicks through the real window, with both real programs on a fake PC. Windows open on the screen for a moment.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { tellGame } from './stand-ins.mjs';
import { DESK, FakePc, MESSAGE } from './toneflip.mjs';
import { until } from './until.mjs';

const GAME = {
  id: 1,
  screen: DESK.monitors[0].connected.screen,
  class: 'Game',
  title: 'Hunt: Showdown',
  program: 'HuntGame.exe',
};
const HUNT = `
welcomed = true
[[games]]
name = "Hunt"
programs = ["HuntGame.exe"]
monitors.AUS1B5E = { mode = 7, settings = { gamma = 80 } }
`;

/** A click on the tray icon, in the upper left corner of the screen. */
const clickOnIcon = (pc, kind = 0x400) => pc.post(MESSAGE.icon, (5 << 16) | 5, (1 << 16) | kind);
// Clicks count only until the panel is there, and again when the time for a double click is over.
const panelAfterClick = (pc, window, isThere) =>
  until(isThere ? 'the panel' : 'a click that closes the panel', async () => {
    const panel = window
      .context()
      .pages()
      .find((page) => page !== window);
    if (Boolean(panel) === isThere) return panel ?? true;
    await clickOnIcon(pc);
  });
// Windows can refuse this for a moment, when somebody has just clicked or typed or a new window takes the front back.
const gameToFront = () =>
  until('the stand-in game in front', async () => {
    await tellGame('front');
    return (await tellGame('who')) === 'stand-in-game';
  });
const ended = (page) => until('the end of the window program', () => !page.context().browser().isConnected());

test('a game gets its own picture, from the first start on', async (t) => {
  const pc = new FakePc(t, { realWindow: true, windows: [[GAME, true]] });
  await pc.start();
  const page = await pc.page();
  await page.getByRole('heading', { name: 'Both monitors are ready' }).waitFor();
  await page.getByRole('button', { name: 'Add your first program' }).click();
  await page.getByText('HuntGame.exe').click();
  await page.getByRole('button', { name: 'Add Hunt: Showdown' }).click();
  await page.getByText('Hunt: Showdown is on').waitFor();
  await pc.sent('1 DC=5', '1 72=80', '1 E5=2');

  await page.getByRole('slider', { name: 'Brightness' }).press('ArrowLeft');
  await pc.sent('1 10=89');
  await pc.change({ windows: [] });
  await page.getByText('Desktop is on').waitFor();
  await pc.sent('1 DC=10');

  await page.getByRole('button', { name: 'Settings' }).click();
  assert.ok(await pc.autostart());
  await page.getByRole('switch', { name: 'Start with Windows' }).click();
  await until('the end of autostart', async () => !(await pc.autostart()));

  await page.getByRole('button', { name: 'Close to tray' }).click();
  await ended(page);
});

test('a right click on a profile offers to remove it', async (t) => {
  const pc = new FakePc(t, {
    realWindow: true,
    profiles: `${HUNT}[[games]]\nname = "Doom"\nprograms = ["doom.exe"]\n`,
  });
  await pc.start();
  const page = await pc.page();
  const entry = (name) => page.getByRole('button', { name: new RegExp(`^${name}`) });
  const menu = (name) => page.getByRole('menu', { name });
  const rightClick = (name, x) => entry(name).click({ button: 'right', position: { x, y: 6 } });

  await rightClick('Hunt', 60);
  await menu('Hunt').waitFor();
  await rightClick('Hunt', 30);
  await menu('Hunt').waitFor();
  await rightClick('Doom', 30);
  await menu('Doom').waitFor();
  assert.equal(await page.getByRole('menu').count(), 1);
  await rightClick('Desktop', 30);
  await menu('Doom').waitFor({ state: 'hidden' });
  assert.equal(await page.getByRole('menu').count(), 0);

  await entry('Hunt').focus();
  await page.keyboard.press('ContextMenu');
  await menu('Hunt').waitFor();
  await page.keyboard.press('Escape');
  await menu('Hunt').waitFor({ state: 'hidden' });
  assert.ok(await entry('Hunt').evaluate((button) => button === document.activeElement));

  await rightClick('Hunt', 60);
  await page.getByRole('menuitem', { name: 'Remove this profile' }).click();
  await page.getByText('Remove Hunt and its settings?').waitFor();
  assert.match(pc.read('profiles.toml'), /Hunt/);
  await page.getByRole('button', { name: 'Remove', exact: true }).click();
  await entry('Hunt').waitFor({ state: 'detached' });
  await until('the saved profiles', () => !pc.read('profiles.toml').includes('Hunt'));
  assert.match(pc.read('profiles.toml'), /Doom/);
  await pc.sent();
  await page.getByRole('button', { name: 'Close to tray' }).click();
  await ended(page);
});

test('the programs of a profile can be added, changed and deleted', async (t) => {
  const pc = new FakePc(t, { realWindow: true, profiles: HUNT });
  await pc.start();
  const page = await pc.page();
  await page.getByRole('button', { name: /^Hunt/ }).click();
  const program = (name) => page.getByRole('button', { name, exact: true });
  const item = (name) => page.getByRole('menuitem', { name });
  const field = page.getByRole('combobox');

  await program('HuntGame.exe').click({ button: 'right' });
  await item('Edit').waitFor();
  assert.equal(await page.getByRole('menuitem').count(), 1);
  await page.keyboard.press('Escape');
  await item('Edit').waitFor({ state: 'detached' });

  await program('Add another program').click();
  await field.fill('HuntLauncher');
  // A right click in the field is for pasting.
  await field.click({ button: 'right' });
  await field.press('Enter');
  await program('HuntLauncher.exe').click({ button: 'right' });
  await item('Edit').click();
  assert.ok(await field.evaluate((input) => input === document.activeElement));
  await field.fill('huntgame.exe');
  await program('Save').click();
  await page.getByText('huntgame.exe already belongs to Hunt.').waitFor();
  await field.fill('HuntEditor.exe');
  await program('Save').click();
  await field.waitFor({ state: 'detached' });
  await program('HuntGame.exe').click({ button: 'right' });
  await item('Delete').click();
  await program('HuntGame.exe').waitFor({ state: 'detached' });
  await until('the saved profiles', () => /programs = \[\s*"HuntEditor.exe",?\s*\]/.test(pc.read('profiles.toml')));
  await page.getByRole('button', { name: 'Close to tray' }).click();
  await ended(page);
});

test('the panel picks a profile, opens the window and quits', async (t) => {
  const pc = new FakePc(t, { realWindow: true, profiles: HUNT });
  await pc.start('--background');
  await clickOnIcon(pc);
  const panel = await pc.page();
  await panel.getByText('Hunt', { exact: true }).click();
  await pc.sent('1 DC=7', '1 72=80');
  assert.deepEqual(await panel.evaluate(() => [screenX, screenY, innerWidth]), [0, 0, 396]);
  assert.equal(await panel.evaluate(() => innerHeight), await panel.evaluate(() => document.body.offsetHeight));

  await panel.getByRole('button', { name: 'Open Toneflip' }).click();
  const pages = () => panel.context().pages();
  const window = await until(
    'the window without the panel',
    () => pages().length === 1 && pages()[0] !== panel && pages()[0],
  );
  await window.getByRole('heading', { name: 'Hunt', level: 1 }).waitFor();
  // Windows puts a minimised window far away from every screen.
  const isMinimised = () => window.evaluate(() => screenX < -30_000);
  await window.getByRole('button', { name: 'Minimise' }).click();
  await until('the minimised window', isMinimised);
  await pc.launch().ended;
  await until('the window again', async () => !(await isMinimised()));

  await panelAfterClick(pc, window, true);
  await panelAfterClick(pc, window, false);
  await (await panelAfterClick(pc, window, true)).getByRole('button', { name: 'Quit' }).click();
  assert.equal(await pc.ended(), 0);
  assert.deepEqual(pc.log(), ['1 DC=7', '1 72=80', '1 DC=10']);
  await ended(panel);
});

test('a double click on the icon opens the window and leaves no panel behind', async (t) => {
  const pc = new FakePc(t, { realWindow: true, profiles: HUNT });
  await pc.start('--background');
  for (const kind of [0x400, 0x203, 0x400]) await clickOnIcon(pc, kind);
  const context = (await pc.page()).context();
  const window = await until('the window alone', async () => {
    const [page, ...others] = context.pages();
    if (!page || others.length > 0) return;
    // The panel can close while it is asked.
    const buttons = page.getByRole('button', { name: 'Close to tray' });
    return (await buttons.count().catch(() => 0)) && page;
  });
  await pc.looks(25);
  assert.deepEqual(context.pages(), [window]);
  await window.getByRole('button', { name: 'Close to tray' }).click();
  await ended(window);
});

test('the panel closes when another window comes to the front, and the click that did it does not open it again', async (t) => {
  const pc = new FakePc(t, { realWindow: true, profiles: HUNT });
  await pc.start('--background');
  await tellGame('show');
  t.after(() => tellGame('close'));
  await clickOnIcon(pc);
  const panel = await pc.page();
  const isInFront = async () => (await tellGame('who')) === 'toneflip-window';
  await until('the panel in front (leave the terminal in front while the tests run)', isInFront);
  // In its first moment, a new window can still take the front back. The next click counts only when the time for a double
  // click is over.
  await pc.looks(50);
  const closed = panel.waitForEvent('close');
  await gameToFront();
  await closed;
  await clickOnIcon(pc);
  await ended(panel);
});

test('a panel that Windows does not let come to the front stays open until it opens the window', async (t) => {
  const pc = new FakePc(t, { realWindow: true, profiles: HUNT });
  await pc.start('--background');
  // If somebody is using this PC, Windows refuses the front to the stand-in game too. The panel can't come there either way.
  for (const command of ['show', 'front', 'keep']) await tellGame(command);
  t.after(() => tellGame('close'));
  await clickOnIcon(pc);
  const panel = await pc.page();
  await panel.getByRole('button', { name: 'Quit' }).waitFor();
  // The panel gets the height of its page when it is shown.
  await until('the panel', () => panel.evaluate(() => innerHeight === document.body.offsetHeight));
  await pc.looks(25);
  assert.notEqual(await tellGame('who'), 'toneflip-window');
  assert.ok(panel.context().browser().isConnected());
  const closed = panel.waitForEvent('close');
  await panel.getByRole('button', { name: 'Open Toneflip' }).click();
  await closed;
  // A click on the icon closes it as well.
  const window = await until('the window', () => panel.context().pages()[0]);
  await panelAfterClick(pc, window, true);
  await panelAfterClick(pc, window, false);
  await window.getByRole('button', { name: 'Close to tray' }).click();
  await ended(window);
});

test('a window that is wanted while the last one closes opens and stays', async (t) => {
  const pc = new FakePc(t, { realWindow: true, profiles: HUNT });
  await pc.start();
  let page = await pc.page();
  for (const pause of [0, 100, 200, 300]) {
    await page.getByRole('heading', { name: 'Desktop', level: 1 }).waitFor();
    const closed = page.waitForEvent('close');
    await page.getByRole('button', { name: 'Close to tray' }).click();
    await closed;
    await new Promise((done) => setTimeout(done, pause));
    await pc.launch().ended;
    page = await pc.page();
    await pc.looks(25);
    assert.ok(page.context().browser().isConnected(), `after ${pause} ms`);
  }
});

test('a window whose page crashes comes back, but not for ever and not from behind', async (t) => {
  const pc = new FakePc(t, { realWindow: true, profiles: HUNT });
  await pc.start();
  const isInFront = async () => (await tellGame('who')) === 'toneflip-window';
  const open = async () => {
    const page = await pc.page();
    await page.getByRole('heading', { name: 'Desktop', level: 1 }).waitFor();
    return page;
  };
  const processes = async (page, part) => {
    const browser = await page.context().browser().newBrowserCDPSession();
    const { processInfo } = await browser.send('SystemInfo.getProcessInfo');
    return processInfo.filter(({ type }) => type === part).map(({ id }) => id);
  };
  /** Ends this part of the browser behind the page, as a crash does. */
  const end = async (page, part) => {
    for (const id of await processes(page, part)) process.kill(id);
  };
  const crash = async (page, part) => {
    // `waitForEvent` would already fail when the page crashes.
    const closed = new Promise((done) => page.once('close', done));
    await end(page, part);
    await closed;
  };
  let page = await open();
  await until('the window in front (leave the terminal in front while the tests run)', async () => {
    if (await isInFront()) return true;
    await pc.launch().ended; // Windows refuses the front when somebody has just clicked or typed.
  });
  // The browser starts its graphics part again by itself. On a busy PC, both starts take a while.
  const graphics = await until('the graphics part', async () => {
    const found = await processes(page, 'GPU');
    return found.length > 0 && found;
  });
  await end(page, 'GPU');
  await until('a new graphics part', async () => (await processes(page, 'GPU')).some((id) => !graphics.includes(id)));
  await pc.looks(25);
  assert.ok(!page.isClosed());
  for (const part of ['browser', 'renderer', 'browser', 'renderer', 'renderer']) {
    await crash(page, part);
    page = await open();
    await until('the window in front again', isInFront);
  }
  await crash(page, 'renderer');
  await ended(page);

  await pc.launch().ended;
  page = await open();
  t.after(() => tellGame('close'));
  await tellGame('show');
  await gameToFront();
  await crash(page, 'renderer');
  await ended(page);
});

test('the window stays on its page and starts nothing else', async (t) => {
  const pc = new FakePc(t, { realWindow: true, profiles: HUNT });
  await pc.start();
  const page = await pc.page();
  await page.getByRole('heading', { name: 'Desktop', level: 1 }).waitFor();
  const address = page.url();
  const open = (target, file) =>
    page.evaluate((what) => window.__TAURI_INTERNALS__.invoke('open', what).then(String, String), { target, file });
  assert.equal(await open('report', 'missing.txt'), 'null');
  assert.match(await open('calc.exe'), /unknown variant/);
  for (const link of ['file:///C:/Windows/System32/calc.exe', 'http://localhost/'])
    assert.equal(await page.evaluate((link) => window.open(link), link), null);
  await page.evaluate(() => {
    location.href = 'https://example.com/';
  });
  await pc.looks(20);
  assert.equal(page.url(), address);
});
