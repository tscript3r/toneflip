# Contributing

Thank you for helping. The most useful thing you can do is to add your monitor. What you contribute gets the project's [MIT licence](LICENSE).

## Add your monitor

Toneflip works with every monitor that accepts commands from the PC. With a description file, a model also gets its picture modes and extra settings. A new model needs a new file, not new code.

**If the Monitors page offers "Test my monitor", use that.** The test tries every setting in every picture mode, and you check the names. Then open the file from `%APPDATA%\Toneflip\monitors` and paste its text into a monitor issue, because GitHub doesn't accept `.toml` files there. Or put it into `monitors/` as `<maker>-<model>.toml` and open a pull request. The steps below are for all other monitors.

1. **Make a report.** In Toneflip, open Monitors and select "Make a report" next to your monitor. The text file says what the monitor supports. It has no serial number in it. If you want to stop here, open a monitor issue and attach the file. Someone else can do the rest.
2. **Write the file.** Copy [`monitors/asus-xg27acmg.toml`](monitors/asus-xg27acmg.toml) to `monitors/<maker>-<model>.toml` and change it. The table below explains the fields.
3. **Check the file.** `cargo test -p toneflip-core` reads every file in `monitors/` and says what is wrong with yours.
4. **Try every setting in every picture mode.** Build Toneflip with your file (see below) and move each setting. Look at the monitor's own menu too: it shows whether a code means what you think. Toneflip reads every change back and tells you when the monitor refuses it. Then that mode locks the setting.
5. **Open a pull request** with the file, and attach the report.

Only use codes whose meaning you know. Some codes reset the monitor, switch its input or turn it off. A few write to the memory of the monitor's own program and can break it for good. Toneflip blocks the known ones (`04`, `05`, `06`, `08`, `0A`, `60`, `B0`, `D6`, `EF`, `F1`, `FE`), but every maker has codes of its own.

| Field | What it says |
|---|---|
| `model` | The hardware code from the report, such as `AUS1B5E` |
| `name`, `short-name`, `note` | What the app shows |
| `[picture-mode]` | The code of the picture modes, often `0xDC`, and the modes. Leave it out if the monitor has none |
| `locks` | The settings that can't be changed in this mode |
| `levels` | What the mode has when nobody has changed it |
| `[[settings]]` | The settings, in the order in which the app shows and sends them: a `slider` with its highest level, and a `step` if the monitor has only every so many levels, or `choices` |
| `needs` | Another setting that must have a certain level first, such as the custom temperature for red, green and blue |
| `disturbs` | Other settings that the monitor changes by itself when this one changes |
| `holds` | Settings that are fixed while this choice is on, with the level that they then have |
| `gamma`, `lift`, `neutral` | How the choice or slider changes the tone curve that the app draws |
| `[[looks]]` | The four looks to start from when a game is added: Neutral, Brighter shadows, Deeper blacks, More contrast |

## Add a maker's table

A file in [`monitors/families/`](monitors/families) describes what the monitors of one maker usually have. Toneflip takes from it only what a monitor confirms, and says that nobody has tested it on that model. Such a file has the fields above and a few more:

| Field | What it says |
|---|---|
| `makers`, `names` | The first three letters of the hardware codes, and how the model names start |
| `requires` | Picture modes by which these monitors can be told from the maker's others |
| `only-while` | A code and the level that it must have, if the numbers of the modes mean something else otherwise |
| `listing` | Where the monitor says which levels it has: in its answer (the default), there or nowhere (`"optional"`), or in the bits of other codes (`masks`) |
| `replaces` | Another mode that a monitor with this one lists but refuses |

Say in the file where the numbers come from. Use only sources whose licence allows it, and leave out codes that mean something else on some models.

## Change the code

You need the tools from [Build it yourself](README.md#build-it-yourself).

- `npm.cmd run check` runs everything that needs no special monitor: formatting, lints, all tests, known problems and licences of the libraries, and the promises below. A pull request must pass it. GitHub leaves out the tests that open Toneflip's window, and the coverage of the Rust code, so run it on your own PC before you open one. All of our own code must run in the tests. Leave the terminal in front while it runs, because Windows lets the tests' windows come to the front only then.
- `npm.cmd run check:hardware` changes every setting of a real ASUS XG27ACMG and an NVIDIA card, reads it back and restores it. Then the real tray program switches profiles while a stand-in program plays the game. The screen changes its look for about a minute. Run `check` once before it, because that builds the stand-in game. Run it if you change `crates/hardware` or `crates/tray`.
- `npm.cmd run installer` builds the installer. It needs [NSIS 3](https://nsis.sourceforge.io).

| Folder | Job |
|---|---|
| `crates/core` | All rules: settings, profiles, monitor descriptions, when to switch. No Windows calls |
| `crates/hardware` | Monitor commands, NVIDIA, gamma ramp, front window |
| `crates/tray` | `toneflip.exe`, which always runs in the tray |
| `window` | `toneflip-window.exe`, which runs only while a window is open |
| `e2e` | Tests with both real programs and a fake PC |
| `monitors` | One description file per model, and one table per maker in `families` |

These promises never change:

- Toneflip never opens a game or an anti-cheat, reads its memory, draws over it, hooks into it, or presses keys.
- It sends nothing to the monitor while a game is visible and its profile is on.
- The program in the tray has no network code.
- It needs no administrator rights and no driver.
