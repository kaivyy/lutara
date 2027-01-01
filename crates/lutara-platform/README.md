# lutara-platform

Optional Linux and experimental Windows desktop window lifecycle, custom window chrome handling, `softbuffer` CPU presenter, lazy X11 text clipboard, and opt-in AT-SPI accessibility bridge for the [Lutara](https://github.com/kaivyy/lutara) GUI framework by KaivyLabs.

Currently qualified for Linux Xvfb/headless integration targets only; physical desktop, Windows, and macOS native services remain open gates. Most applications should enable `desktop-cpu`, `desktop-gpu`, `native-clipboard`, or `accessibility` on the [`lutara`](https://github.com/kaivyy/lutara) facade crate.

Status: development preview (`0.1.0-dev.10`). Dual-licensed under `MIT OR Apache-2.0`.
