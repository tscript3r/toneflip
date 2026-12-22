<img src="assets/icons/app/icon-128.png" width="96" alt="">

# Toneflip

Each game gets its own picture. Toneflip changes your monitor's own settings, and the graphics card's colours if you want, while a game is visible. When the game is hidden, minimised or closed, your normal picture comes back.

It is a free Windows 11 app that waits in the tray.

## What it touches

- **It changes** the monitor's own settings over the display cable (DDC/CI). NVIDIA vibrance, hue and gamma change only in profiles where you turn them on.
- **It reads** which program is in front and on which monitor, twice a second, and the names of running programs.
- **It never** opens a game, reads its memory, draws over it, presses keys or changes its files.

No game maker has reviewed Toneflip. For games with anti-cheat, use only the monitor settings and leave the graphics card part off.

## Monitors

Toneflip works with every monitor that accepts commands from the PC. Models with a description file in [`monitors/`](monitors) get all their settings. Other models get brightness, contrast, colour temperature and red, green and blue, as far as the monitor supports them.

## Build it yourself

You need Windows 11, [Rust](https://rustup.rs), [Node.js](https://nodejs.org) 26 and the Visual Studio Build Tools with the C++ workload.

```powershell
npm.cmd ci
npm.cmd run check
```

`check` needs `cargo-llvm-cov` and `cargo-deny`. It builds both programs into `target/release` and runs every test that needs no monitor.

## Licence

[MIT](LICENSE)
