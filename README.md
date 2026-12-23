<img src="assets/icons/app/icon-128.png" width="96" alt="">

# Toneflip

[![Check](https://github.com/tscript3r/toneflip/actions/workflows/check.yml/badge.svg)](https://github.com/tscript3r/toneflip/actions/workflows/check.yml)

Each game or other program gets its own picture. Toneflip changes your monitor's own settings, and the graphics card's colours if you want, while the program is visible. When it is hidden, minimised or closed, your normal picture comes back. If you prefer, a profile can also stay on until its program is closed.

It is a free Windows 11 app that waits in the tray.

<img src="assets/screenshots/window.png" width="760" alt="Toneflip's window: the profile of a game with its picture mode, gamma, contrast and saturation, a tone curve, and test pictures for shadows and colours">

<img src="assets/screenshots/panel.png" width="260" alt="The panel of the tray icon: a list of profiles, a switch for automatic switching, and buttons to open Toneflip and to quit">

## Install and use it

1. Download the setup from the [latest release](../../releases/latest) and start it. It needs no administrator rights. The setup has no signature yet, so Windows may warn you about an unknown publisher.
2. Your present picture is saved as the Desktop profile. Toneflip goes back to it whenever no other profile is on.
3. Start a game or another program, double-click Toneflip's icon next to the clock, and choose **Add**. Every change shows at once while the program is visible. If a game has more than one program, add the others with the plus in its profile. A right click on a program edits or deletes it.

Toneflip starts with Windows. You can turn that off in its settings. To remove it, use Windows' list of installed apps. It then asks whether to delete your profiles.

## What it touches

- **It changes** the monitor's own settings over the display cable (DDC/CI). NVIDIA vibrance, hue and gamma change only in profiles where you turn them on.
- **It reads** which program is in front and on which monitor, twice a second, and the names of running programs.
- **It asks** GitHub for a newer version when its window opens. You can turn that off in the settings. It sends no usage data.
- **It never** opens a game, reads its memory, draws over it, presses keys or changes its files.

No game maker has reviewed Toneflip. For games with anti-cheat, use only the monitor settings and leave the graphics card part off.

## Good to know

- A picture mode of the monitor keeps the values that a profile gave it. Toneflip puts them back when another profile uses the same mode, but not when you choose that mode with the monitor's own buttons.
- A monitor saves its settings in a small memory, which can wear out after a very large number of changes. Toneflip sends a setting only if the monitor has another value, so a switch is usually one command.
- If a profile uses the graphics card part, don't run another program that changes the screen's colours, such as f.lux, at the same time.
- Windows can't minimise some games. When you press Win+D, Toneflip treats a game under the desktop as hidden.
- RivaTuner Statistics Server, which comes with MSI Afterburner, can crash the part of Windows that draws Toneflip's window. If you are using the window, it opens again by itself. Otherwise it closes. Your picture stays as it is. To stop these crashes, add a profile for `msedgewebview2.exe` in RivaTuner and set its **Application detection level** to **None**. The file is in the version folder inside `C:\Program Files (x86)\Microsoft\EdgeWebView\Application`.

## Monitors

Toneflip works with every monitor that accepts commands from the PC. How much it can change depends on the model. The Monitors page shows which of these yours has:

- **Full support:** every setting was tried on this model. It has a description file in [`monitors/`](monitors).
- **Full settings, not tested on this model:** picture modes and extra settings from the maker's usual codes, as far as your monitor confirms them. This is for many gaming monitors of ASUS (ROG and TUF from about 2022 on), LG (UltraGear), AOC and Samsung (Odyssey). Select **Test my monitor**, and Toneflip tries every setting in about two minutes and puts it back. Then your model has full support on your PC, and you can share the result.
- **Standard settings:** brightness, contrast, colour temperature and red, green and blue, as far as the monitor supports them.

## Build it yourself

You need Windows 11, [Rust](https://rustup.rs), [Node.js](https://nodejs.org) 26 and the Visual Studio Build Tools with the C++ workload.

```powershell
npm.cmd ci
npm.cmd run check
```

`check` needs `cargo-llvm-cov` and `cargo-deny`. It builds both programs into `target/release` and runs every test that needs no monitor.

## Licence

[MIT](LICENSE). The libraries and fonts inside the app have their own licences. You find them under **Settings > Licences**.

Toneflip is an independent project. NVIDIA, ASUS and the makers of the other monitors and games named here have nothing to do with it. Their names and trademarks belong to them.
