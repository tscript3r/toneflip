# Toneflip: build plan

Status: waiting for approval. "Toneflip" is a working name. Delete this file when version 1.0 is out.
Design: https://claude.ai/artifact/AN8x59fEJLUf1Jk2AGFZo1 (private to the owner)

## What it does

Each game gets its own picture: monitor settings and, if wanted, graphics card colours. Toneflip starts with Windows and waits in the tray. While a game is visible, its profile is on. When the game is hidden, minimised or closed, the Desktop profile comes back.

It is a public, open-source Windows app. It works with every monitor that accepts commands from the PC (DDC/CI). Models with a description file get all their settings; other models get the standard ones.

## Two programs

| Program | Runs | Job |
|---|---|---|
| `toneflip.exe` | Always, in the tray | Watches which program is in front, switches profiles, talks to the monitor and the graphics card |
| `toneflip-window.exe` | Only while a window is open | The modern interface. Contains no hardware code |

Why two: the usual window libraries for Rust (tao, which Tauri uses, and winit) contain a function that presses a fake Alt key to bring a window to the front. With two programs, that code is not loaded while a game runs, unless the user opens the window. The background program also stays small.

The tray program starts the window program and talks to it through its standard input and output. No other program can connect.

**Technology**
- Tray program: Rust with `windows-sys`, `serde` and `toml`.
- Window program: Tauri 2, TypeScript, React and Vite. It uses WebView2, which is part of Windows 11.
- The window program never calls the function with the fake key press (`set_focus`).

## Promises and how each one is checked

| Promise | Check |
|---|---|
| Never opens, reads or hooks a game or an anti-cheat, and never presses keys | A check in every build searches `toneflip.exe` for `OpenProcess`, `ReadProcessMemory`, `WriteProcessMemory`, `CreateRemoteThread`, `SetWindowsHookEx`, `SetWinEventHook` and `SendInput`, and fails if one is there. The prototype had none |
| No admin rights, driver, overlay or game files | Not in the design. Both programs ask for normal user rights only |
| The Desktop profile always comes back | Tests for hidden, minimised, closed, app exit, app start, sleep and display change |
| Nothing is sent to the monitor while you play | The app writes only when the profile changes. A test counts the writes |
| The background program never goes online | It has no network code. Only the window looks for new versions |
| At most 10 MB of memory in the tray | Measured after 200 simulated switches. The prototype used 1.3 to 3.4 MB. The window may use 100 to 200 MB while it is open |

## Monitors

- **A description file per model** (`monitors/asus-xg27acmg.toml`): the names of its picture modes, its extra settings, their codes and values, and which settings each mode locks. A new model needs a new file, not new code.
- **Unknown models** get brightness, contrast, colour temperature and red, green, blue, as far as the monitor says it supports them.
- **"Make a report"** saves what a monitor supports as a text file. The user reads it and shares it. The app sends nothing.
- **Blocked for every model:** power, factory reset, input selection and saving to the monitor's memory. A description file that contains one of these codes fails its test.
- Monitors are found by model, because Windows can renumber displays. New models start with "Profiles may change this monitor" off.

## What a profile can change

A profile keeps its settings per monitor model. Every setting can be left alone: it then stays as the picture mode has it, or neutral on the graphics card.

| Where | Setting | Values on the ASUS XG27ACMG |
|---|---|---|
| Monitor | Picture mode | Cinema, Scenery, sRGB, User, Racing, RTS/RPG, FPS, MOBA, Night Vision, sRGB Cal |
| Monitor | Brightness, contrast, saturation | 0-100 |
| Monitor | Gamma | 1.8, 2.0, 2.2, 2.4, 2.6 |
| Monitor | Colour temperature | 6500K, 7500K, 9300K, or custom red, green and blue 0-100 |
| Monitor | Shadow Boost | off, 1, 2, 3, dynamic |
| Monitor | Blue light filter | 0-4 |
| Monitor | Overdrive | 0-20 |
| Graphics card | Vibrance | 50-100% (50% neutral), NVIDIA only |
| Graphics card | Hue | 0-359 degrees (0 neutral), NVIDIA only |
| Graphics card | Brightness, contrast, gamma | 0-100%, 0-100%, 0.30-2.80 (neutral: 50%, 50%, 1.00) |

## When it switches

- The front window on a monitor decides. If its program belongs to a profile, that profile is on. Otherwise the Desktop profile is.
- Clicking on another monitor changes nothing while the game is still visible.
- The Start menu, taskbar, Alt-Tab view, NVIDIA overlay and Toneflip itself don't count.
- The app asks Windows twice a second. A change must hold for two checks (up to 1 second), so a quick Alt-Tab does nothing.
- A profile picked by hand in the tray stays until the next game appears or disappears.
- "Show it now" shows the edited profile live until the user stops it or closes the window.
- A newer switch replaces an older one that is still waiting.

## Tests

| What | How | Where |
|---|---|---|
| Rules, profiles, config, monitor descriptions | Unit tests with fake monitors and graphics cards. The build fails below 100% of lines | Every commit |
| Interface | Component tests for each screen and state. Same limit | Every commit |
| Both programs together | Clicks through the real window with fake hardware | Every commit |
| Real monitor and graphics card | Changes each setting, reads it back and restores it | On this PC before each release, because GitHub's machines have no such monitor |

Lines that only run on real hardware are listed by file name and counted in the hardware test, not hidden.

## Parts

| Folder | Job |
|---|---|
| `crates/core` | Setting types with their allowed range, profiles, config file, monitor descriptions, switching rules. No Windows calls |
| `crates/hardware` | DDC/CI, NVIDIA, gamma ramp, front window. Each in its own file behind a trait, so AMD and Intel can follow |
| `crates/tray` | `toneflip.exe`: connects the parts, tray icon, start with Windows |
| `window/` | `toneflip-window.exe`: Tauri and the interface |
| `monitors/` | One description per model |
| `assets/`, `scripts/` | Logo, icons and the script that draws them (done) |

Config: `%APPDATA%\Toneflip\profiles.toml`, written to a second file first and then swapped, so a crash can't destroy it.

## Steps

| # | Work | Done when |
|---|---|---|
| 1 | Try every setting in all 10 modes of the ASUS and restore it. The screen changes looks for about a minute, and the user checks the monitor's menu once | There is a table of what each mode locks and how long a switch takes |
| 2 | Project base: both programs empty, licence, README, build on GitHub's machines, coverage limit, search for forbidden functions | An empty build passes every check. Window start time and memory are measured |
| 3 | `core` | Tests pass for every rule above |
| 4 | `hardware` and `window` side by side, without shared files | The hardware test passes on the ASUS. All designed screens work with fake hardware |
| 5 | `tray`: connect everything | Switching works with Notepad standing in for the game |
| 6 | Installer without admin rights, new-version notice, signing | Install, update and remove work on a clean Windows user |
| 7 | All checks once, then the user tunes the Tarkov profile in the game | Every promise in the table holds, and it looks right to the user |
| 8 | Public: CONTRIBUTING with "add your monitor", SECURITY, CHANGELOG, first release | Only after the user's yes for the repository and for the release |

One commit per step at least, each after its checks pass.

## Not in version 1.0

HDR profiles, AMD and Intel colours, hotkeys, an overlay, schedules, resolution switching, and the monitor's crosshair, timer and FPS counter.

## Risks

1. **No game maker has approved a tool like this.** Battlestate blocked a colour tool (DWM_lut) in 2023. No ban for monitor settings was found, but the risk is not zero. The Tarkov profile uses monitor settings only, and the app says this openly.
2. **NVIDIA's own gamma slider** comes on top of everything. The app can't reset it, so it warns when the saved value isn't 1.00.
3. **Vibrance and hue** use NVIDIA functions without official documentation. If a driver update breaks them, those two settings switch off and the rest keeps working.
4. **Two ASUS codes to confirm:** Shadow Boost (`0xE5`) and blue light filter (`0xE6`). Step 1 settles it.
5. **Without a signature, Windows warns people who download the app.** SignPath signs open-source projects for free, but it must accept the project first, and it needs an approved open-source licence. Whether its signature removes the warning at once is not confirmed.
6. **The tray panel may open slowly**, because the window program starts first. If step 2 measures more than half a second, that program stays loaded while no game is visible.
