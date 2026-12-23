# Toneflip: build plan

Status: ready to build. Progress is in the Steps table. Delete this file and `design/` when version 1.0 is out.

- **Name:** Toneflip. **Licence:** MIT.
- **Design:** https://claude.ai/artifact/AN8x59fEJLUf1Jk2AGFZo1 (private to the owner). `design/` holds a copy from 2026-12-22: a picture and the source of every screen. If the canvas is newer, the canvas wins.

## What it does

Each game or other program gets its own picture: monitor settings and, if wanted, graphics card colours. Toneflip starts with Windows and waits in the tray. While a game is visible, its profile is on. When the game is hidden, minimised or closed, the Desktop profile comes back.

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
- The window program never calls the function with the fake key press (`set_focus`, `force_window_active` in tao's source). To come to the front, the tray program calls `AllowSetForegroundWindow` for it and the window program calls `SetForegroundWindow` itself.

## Promises and how each one is checked

| Promise | Check | Result on the final build of 1.0 (2026-12-22) |
|---|---|---|
| Never opens, reads or hooks a game or an anti-cheat, and never presses keys | A check in every build searches `toneflip.exe` for `OpenProcess`, `ReadProcessMemory`, `WriteProcessMemory`, `CreateRemoteThread`, `SetWindowsHookEx`, `SetWinEventHook` and `SendInput`, and fails if one is there. The prototype had none | None of them is there |
| No admin rights, driver, overlay or game files | Not in the design. Both programs ask for normal user rights only | Both do. The installer asks for no more either |
| The Desktop profile always comes back | Tests for hidden, minimised, closed, app exit, app start, sleep and display change | All pass. On the real ASUS, the installed program needs 1.8 to 2.4 s to bring it back, and 1.4 s when it quits. A game's profile is on after 1.4 to 1.6 s |
| Nothing is sent to the monitor while you play | The app writes only when the profile changes. A test counts the writes | Passes |
| The background program never goes online | It has no network code. Only the window looks for new versions | No connection, and no network library in `toneflip.exe` |
| At most 10 MB of memory in the tray | Measured after 200 simulated switches. The prototype used 1.3 to 3.4 MB. The window may use 100 to 200 MB while it is open | 5.7 to 6.0 MB on this PC (3.8 to 4.1 MB in the Task Manager), 3.0 to 3.2 MB after 200 simulated switches. An open window: 194 MB in 7 processes |

## Monitors

- **A description file per model** (`monitors/asus-xg27acmg.toml`): the names of its picture modes, its extra settings, their codes and values, and which settings each mode locks. A new model needs a new file, not new code.
- **A table per maker** (`monitors/families/`): gives a model without a file its picture modes and extra settings, as far as the monitor confirms them. The window says that nobody has tested them on this model.
- **"Test my monitor"** tries every setting of such a model in every picture mode, puts it back and lets the user check the names of the modes. The result is a description file in `%APPDATA%\Toneflip\monitors`. The test ends at once when a game's profile goes on, and then puts everything back.
- **Other models** get brightness, contrast, colour temperature and red, green, blue, as far as the monitor says it supports them.
- **"Make a report"** saves what a monitor supports as a text file. The user reads it and shares it. The app sends nothing.
- **Blocked for every model:** power, factory reset, input selection, saving to the monitor's memory, and three codes that can overwrite the program of some monitors. A description file that contains one of these codes fails its test.
- Monitors are found by model, because Windows can renumber displays. New models start with "Profiles may change this monitor" off.

## What a profile can change

A profile keeps its settings per monitor model. Every setting can be left alone: it then stays as the picture mode has it, or neutral on the graphics card.

| Where | Setting | Values on the ASUS XG27ACMG |
|---|---|---|
| Monitor | Picture mode | Cinema, Scenery, User, Racing, RTS/RPG, FPS, MOBA, Night Vision, sRGB. The design shows a tenth one that this monitor refuses |
| Monitor | Brightness, contrast, saturation | 0-100 |
| Monitor | Gamma | 1.8, 2.0, 2.2, 2.4, 2.6 |
| Monitor | Colour temperature | 6500K, 7500K, 9300K, or custom red, green and blue 0-100. Fixed in sRGB, like the contrast |
| Monitor | Shadow Boost | off, 1, 2, 3, dynamic. Fixed in MOBA, Night Vision and sRGB |
| Monitor | Blue light filter | 0-4, only in Racing mode |
| Monitor | VividPixel, which sharpens outlines | 0-100 in steps of 10. Fixed in MOBA |
| Monitor | Overdrive | 0-20 |
| Graphics card | Vibrance | 50-100% (50% neutral), NVIDIA only |
| Graphics card | Hue | 0-359 degrees (0 neutral), NVIDIA only |
| Graphics card | Brightness, contrast, gamma | 0-100%, 0-100%, 0.30-2.80 (neutral: 50%, 50%, 1.00) |

## When it switches

- The front window on a monitor decides. If its program belongs to a profile, that profile is on. Otherwise the Desktop profile is.
- Each profile can be on "while its window is visible" (the default) or "while the program runs". A running program's profile stays on the monitor that showed it last. If it has had no window for 5 seconds, it is on for every monitor. What a monitor shows comes before what only runs.
- Clicking on another monitor changes nothing while the game is still visible.
- The Start menu, taskbar, Alt-Tab view, NVIDIA overlay and Toneflip itself don't count.
- The app asks Windows twice a second. A change must hold for two checks (up to 1 second), so a quick Alt-Tab does nothing.
- A profile picked by hand in the tray stays until the next game appears or disappears.
- "Show it now" shows the edited profile live until the user stops it or closes the window.
- A newer switch replaces an older one that is still waiting.

## Details that are easy to miss

- **Start:** Windows starts the tray program with a flag, and no window opens. Started by hand, the window opens. A second start opens the window of the program that is already running.
- **First start** saves each monitor's current values as the Desktop profile, and the graphics card's gamma ramp, vibrance and hue, so a display calibration isn't lost. The app never saves them again by itself: another tool got stuck in wrong colours that way.
- **Front window per monitor:** the last window that was in front on a monitor counts as long as it is visible there: not minimised, not cloaked and not under the desktop (Win+D only covers a borderless game that can't be minimised). When it is gone, the Desktop profile comes back. When it is visible again, it counts again without a click.
- **Nothing is written** that the monitor already has. A switch to a profile with its own picture mode is usually one command, because each mode remembers its values.
- **Every write** is read back. If the monitor has another level then, the write is sent again, up to 5 times. While a monitor changes something it does not answer, and what is sent to it gets lost without an error. So the app waits for its answer after every write, up to 4 seconds.
- **Live tuning** sends only the newest value, because one write takes 0.2 to 0.8 seconds. Hardware calls run on their own thread, so the tray never freezes.
- **Shutdown and sign-out:** the Desktop profile comes back before Windows ends the app.
- **Tray icon:** a click opens the panel, a double click the window. It follows the taskbar's theme and the screen's scaling, and returns after Explorer restarts.
- **"Add"** is for games and all other programs. It lists visible windows by title and program name. It shows no program icons, because reading an icon opens the game's file.
- **Newer than `design/`:** the logo in the title bar and the pictures of the profiles and starting looks have the gradient of the app icon. The panel's picture is grey while Toneflip is paused. A right click on a profile offers to remove it, after a question. The Desktop has no such menu. In a profile, a plus adds another program, and a click on a program offers to edit or delete it. The only one can't be deleted, because the profile would never be on again.
- **A crashed page** would leave its window black or white for good. The window closes instead. The main window opens again if it was in front, at most 5 times. Behind another program it stays closed, because a new window could disturb a game.
- **A monitor report** never contains the serial number.
- **A broken config file** is kept as a copy. The app starts with the Desktop profile and says what happened.
- **New versions:** if the setting is on, the window asks GitHub when it opens. The repository address is one constant that gets its value in step 8. Tests use a fake server.
- **Fonts** (Sofia Sans, open licence) ship with the app.
- **Fake hardware** for tests is a build option that release builds don't have.

## Tests

| What | How | Where |
|---|---|---|
| Rules, profiles, config, monitor descriptions | Unit tests with fake monitors and graphics cards. The build fails below 100% of lines | Every commit |
| Interface | Component tests for each screen and state. Same limit | Every commit |
| Both programs together | Clicks through the real window with fake hardware | Every commit |
| Real monitor and graphics card | Changes each setting, reads it back and restores it | On this PC before each release, because GitHub's machines have no such monitor |

Lines that only run on real hardware are listed by file name and counted in the hardware test, not hidden.

One command runs everything that needs no hardware: formatting, lints, all tests, the coverage limits, the search for forbidden functions, and known security problems and licences of the libraries. The workflow files for GitHub run the same command. Until the repository is public, it runs only on this PC.

## Parts

| Folder | Job |
|---|---|
| `crates/core` | Setting types with their allowed range, profiles, config file, monitor descriptions, switching rules. No Windows calls |
| `crates/hardware` | DDC/CI, NVIDIA, gamma ramp, front window. Each in its own file behind a trait, so AMD and Intel can follow |
| `crates/tray` | `toneflip.exe`: connects the parts, tray icon, start with Windows |
| `window/` | `toneflip-window.exe`: Tauri and the interface |
| `e2e/` | Clicks through the real window, with both real programs and fake hardware |
| `monitors/` | One description per model. `monitors/captured/` holds what the two monitors on this PC really answered, as test data |
| `assets/`, `scripts/` | Logo, icons and the script that draws them (done). `npm run check` is the one check command |

Config: `%APPDATA%\Toneflip\profiles.toml`, written to a second file first and then swapped, so a crash can't destroy it.

## Steps

| # | Work | Done when | Status |
|---|---|---|---|
| 1 | Try every setting in all 10 modes of the ASUS. Save each mode's values first and restore them all. The screen changes looks for about a minute, and the user checks the monitor's menu once | `monitors/asus-xg27acmg.toml` lists what each mode locks, and the time of a switch is known | done (583667c) |
| 2 | Project base: both programs empty, licence, README, the one check command, workflow files | An empty build passes every check. Window start time and memory are measured | done (aeda55d) |
| 3 | `core` | Tests pass for every rule in this plan | done (8acc31d) |
| 4 | `hardware` and `window` side by side, without shared files | The hardware test passes on the ASUS. All designed screens work with fake hardware | done (620d0a1) |
| 5 | `tray`: connect everything | Switching works with a small test program of our own standing in for the game: shown, hidden, minimised, moved to the other monitor and closed | done (620d0a1) |
| 6 | Installer without admin rights, new-version notice | Install, update and remove work on this PC. Removing leaves no files and no autostart entry, and asks before it deletes profiles | done (889d8f2) |
| 7 | All checks once on the final build. Install it, with a Tarkov profile that uses monitor settings only | Every promise in the table holds, with its measured result | done (4d282fa) |
| 8 | Public, only after the user's yes for each part: repository, signing, first release. CONTRIBUTING with "add your monitor", SECURITY and CHANGELOG are ready before that | The first release is online | open |

Steps 2 and 3 don't need the result of step 1. One commit per step at least, each after its checks pass. Put its short hash into the Status column.

## Not in version 1.0

HDR profiles, AMD and Intel colours, hotkeys, an overlay, schedules, resolution switching, other languages than English, and the monitor's crosshair, timer and FPS counter.

## Risks

1. **No game maker has approved a tool like this.** Battlestate blocked a colour tool (DWM_lut) in 2023. No ban for monitor settings was found, but the risk is not zero. The Tarkov profile uses monitor settings only, and the app says this openly.
2. **NVIDIA's own gamma slider** comes on top of everything. The app can't reset it, so it warns when the saved value isn't 1.00.
3. **Vibrance and hue** use NVIDIA functions without official documentation. If a driver update breaks them, those two settings switch off and the rest keeps working.
4. **Without a signature, Windows warns people who download the app.** SignPath signs open-source projects for free, but it must accept the project first, and it needs an approved open-source licence. Whether its signature removes the warning at once is not confirmed.
5. **The tray panel may open slowly**, because the window program starts first. Step 2 measured 0.28 s, under the limit of half a second, so that program does not stay loaded. The final build needs 0.27 s for the panel (0.31 s the first time) and 0.29 s for the window.
6. **A monitor's memory for its settings may wear out.** [A f.lux forum post](https://forum.justgetflux.com/post/22143) says that some monitors fail after more than 100,000 changes. No measurement and no figure for the ASUS was found. At 50 switches a day, that number would take more than five years. All tests before version 1.0 made about 1,300 changes at most (an estimate).
7. **RivaTuner Statistics Server can crash the window's page.** It comes with MSI Afterburner, so many players run it. It loads its `RTSSHooks64.dll` into other programs, also into WebView2's browser process. About 2.7 s after its start, that process loads the HEVC video decoder and with it `dxgi.dll`, and unloads both a few milliseconds later. RivaTuner 7.3.5 then still reads `dxgi.dll` and crashes the process, in 3 of 18 openings on this PC. Toneflip can't prevent it: turning off WebView2's HEVC features or its graphics card, or global hooks in the window program, changed nothing. So the window doesn't stay empty: see "A crashed page".

## Tested facts

Tested on this PC on 2026-12-22 unless marked otherwise.

**PC:** Windows 11 Pro 26200, RTX 5070 Ti (driver 621.47), Rust 1.100.1 (MSVC), VS Build Tools 2022, Node 26.13.1 (use `npm.cmd`), WebView2 159. Installed in step 2: `llvm-tools`, `cargo-llvm-cov` 0.9.4, `cargo-deny` 0.22.3. The Tauri command line (2.13.1) is there but not needed. `tauri-driver` and the Edge driver are not needed either: the tests connect to the real window through WebView2's debugging port (`playwright-core`).

**Window program (empty page, release build, 2026-12-22):** first picture after 0.27 to 0.28 s, 0.36 s with a new WebView2 folder. 69 MB in all 7 processes together, 3.4 MB of it in `toneflip-window.exe`.

**Fake key press in Tauri 2.13 (tao 0.38):** only `set_focus` and creating a window in fullscreen lead to it. The check command searches our source for both.

**Monitors:** `\\.\DISPLAY1` is the ASUS XG27ACMG (hardware code `AUS1B5E`, main monitor, 2560x1440). `\\.\DISPLAY2` is the Lenovo T24h-20 (`LEN61F0`).

**Monitor commands:** `dxva2.dll`: `GetPhysicalMonitorsFromHMONITOR`, `GetVCPFeatureAndVCPFeatureReply`, `SetVCPFeature`, `DestroyPhysicalMonitor`, `CapabilitiesRequestAndCapabilitiesReply`. No admin rights needed. A read or write takes about 62 ms.

**How the ASUS behaves (measured on 2026-12-22):**
- After a write it is silent: 0.1 s for brightness, contrast, saturation and overdrive, 0.25 s for Shadow Boost, 0.3 to 0.5 s for the temperature, 0.6 to 0.8 s for gamma, 0.4 to 1.0 s for the picture mode. When it answers with the new picture mode, all its other values are right too.
- Its list of abilities (the capabilities string) takes 2.5 s. For 0.4 s after a change of the picture mode it refuses that request.
- A command that is sent while it is silent gets lost, although Windows reports success. Of seven writes in a row only the first one arrived. An answer with the old picture mode always means that the command got lost.
- The blue light filter belongs to Racing mode. In every other mode, any change of it switches the monitor to Racing. It also sets Racing's temperature to custom, and level 4 holds the brightness at 20.
- Own levels: Cinema brightness 90 and 7500K. FPS brightness 100, 6500K, gamma 2.0 and Shadow Boost 3. Racing brightness 90 and custom temperature. Scenery brightness 100, custom temperature and Shadow Boost dynamic. RTS/RPG brightness 90, custom temperature and gamma 2.6. MOBA brightness 90 and custom temperature. Night Vision brightness 30 and custom temperature. All of them: contrast 80, saturation 50, red, green and blue 100, overdrive 10. Not mentioned: gamma 2.2, Shadow Boost and filter off. Racing's brightness, contrast, saturation and overdrive were written by a test before anyone had read them, so its older values are not known.

| Code (ASUS) | Setting | Values |
|---|---|---|
| `0xDC` | Picture mode | 1 Cinema, 2 Scenery, 4 User, 5 Racing, 6 RTS/RPG, 7 FPS, 8 MOBA, 9 Night Vision, 10 sRGB (the design calls it sRGB Cal). The monitor lists 3 as well, but refused it five times |
| `0x10`, `0x12`, `0x8A` | Brightness, contrast, saturation | 0-100 |
| `0x14` | Colour temperature | 5 = 6500K, 6 = 7500K, 8 = 9300K, 11 = custom |
| `0x16`, `0x18`, `0x1A` | Red, green, blue | 0-100 |
| `0x72` | Gamma | 80, 100, 120, 140, 160 = 1.8, 2.0, 2.2, 2.4, 2.6 |
| `0xE5` | Shadow Boost (confirmed in the monitor's menu) | 0 off, 1-3, 4 dynamic |
| `0xE6` | Blue light filter | 0-4 |
| `0xE0` | Overdrive | 0-20 |
| `0x87` | VividPixel. The monitor does not list this code, but answers it. Tried on 2026-12-23 in sRGB and Cinema: taken after 0.06 to 0.37 s, nothing else changed, and each mode kept its own level. It rounds down to tens: 65 becomes 60, 83 becomes 80. The lock in MOBA is from the manual | 0-100 in steps of 10, usually 50 |
| `0xE3`, `0xE4`, `0xEA` | Crosshair, timer, FPS counter | Leave alone |

- Blocked for every model: `0x04`, `0x05`, `0x06`, `0x08`, `0x0A` (factory resets), `0x60` (input), `0xB0` (save), `0xD6` (power), and `0xEF`, `0xF1`, `0xFE`, which write to the memory of the monitor's own program on some models (found in the firmware of the ASUS PG42UQ). Never write an unknown code.
- Each picture mode keeps its own values in the monitor. Tested for all nine: one write to `0xDC` swaps the whole look in 0.3 to 0.8 seconds.
- The ASUS is in sRGB now: brightness 65, contrast 80, 6500K, gamma 2.2, saturation 50, Shadow Boost off, overdrive 10. Mode User holds brightness 80, contrast 80, custom temperature with 100/100/100, gamma 2.2 (the user changed it from 2.6), saturation 50, Shadow Boost 2. Tests must leave both exactly like this.

**NVIDIA** (`nvapi64.dll`, every function comes from `nvapi_QueryInterface(id)`, status 0 is success):

| Id | Function | Tested |
|---|---|---|
| `0x0150E828`, `0xD22BDD7E` | Start, unload | yes |
| `0x35C29134` | Display handle by name: `(char* "\\.\DISPLAY1", void** handle)` | yes |
| `0x4085DE45` | Read vibrance: `(handle, 0, int[4])`, first value `16 \| 1 << 16`, level in the second | yes |
| `0x172409B4` | Set vibrance: `(handle, 0, level)`. Level 0-63, percent = 50 + level / 63 * 50, about 33 ms | yes |
| `0x95B64341` | Read hue: `(handle, 0, int[3])`, first value `12 \| 1 << 16`, angle in the second | yes |
| `0xF5A0F22C` | Set hue: `(handle, 0, angle)` | yes |

**Graphics card brightness, contrast, gamma:** `SetDeviceGammaRamp`. 100 is neutral for all three; 0-100% in the interface is 80-120 for brightness and contrast. For each step `i` of 256:

```text
k = (contrast - 100) / 100
x = i / 255 - 0.5
s = k <= 0 ? (k + 1) * x : x / (1 - k)
y = clamp((brightness - 100) / 100 + s + 0.5, 0, 1)
ramp[i] = round(65535 * y ^ (100 / gamma))
```

Windows refuses the whole ramp if the upper byte of one step is more than 128 away from `i`. Only extreme settings get there. They get the nearest allowed step.

**NVIDIA's own gamma slider** can't be seen in that ramp. Its saved value is in `HKCU\Software\NVIDIA Corporation\Global\NVTweak\Devices\<number>\Color`: value names 3538946-48 brightness, 3538949-51 contrast, 3538952-54 gamma, 100 is neutral. The number is the CRC-32 of everything the monitor says about itself (its EDID, in the registry under `Enum\DISPLAY`). The ASUS is `4031734911-0` and had gamma 156 on 2026-12-22. Only read these values.

**Tarkov:** `EscapeFromTarkov.exe` and `EscapeFromTarkovArena.exe`, borderless. Its anti-cheat service is `BEService.exe`.

## Open questions

None yet.
