# Changelog

## 1.0.6 (2026-12-03)

- The top bar shows the language key (`F2`) and the current language.
- The language chosen with `F2` is kept for the next launch (`~/.config/zerotier-cardputer/lang`).

## 1.0.5 (2026-12-03)

- Gh0st OS: closing the app (Esc held, SIGTERM) now takes its normal way out, in a few milliseconds.
- The app speaks the Gh0st OS shell link: it pauses cleanly behind other apps, and the screen stays on during the help demo and the setup.
- The screen and the keyboard are those the launcher names (`LV_LINUX_FBDEV_DEVICE`, `LV_LINUX_KEYBOARD_DEVICE`), with
  the previous detection as a fallback.
- A quiet app wakes 4 times a second instead of 50, and still answers a key at once.
- `.desktop` file: `X-Gh0st-Permissions=network`; the icon is named after the package.

## 1.0.4 (2026-12-03)

- `H` (or Fn+H) opens the help as a small demo with its chiptune, opening on a 3D model of the
  CardputerZero: what ZeroTier is for, what it needs, how to use it,
  then the ZeroTier address of the device and its network addresses, and the web console (my.zerotier.com). Left/Right
  or Z/C change scene, `M` cuts the sound, Esc goes back.
- Gh0st OS 0.6.0: in the app sandbox `sudo` cannot give root, so the setup screen no longer asks for a password that
  cannot work. It shows the command to type in the Terminal (`Enter` then looks again), or how to turn Isolation off.

## 1.0.3 (2026-12-01)

- Fixes the app not starting on a stock Debian image: it asked for `NotoSansCJK-Medium.ttc`, which the `fonts-noto-cjk` package does not ship (only Regular and Bold), and quit at once with nothing on screen. The fonts now fall back from Medium to Bold to Regular, so any Noto Sans CJK file is enough.

## 1.0.2 (2026-11-27)

- New ZeroStack family icon.

## 1.0.1 (2026-11-26)

- Store install-path rules: binary renamed `/usr/bin/zerotier-cardputer`, setup helper moved to `/usr/lib/zerotier-cardputer/zerotier-setup`.

## 1.0.0 (2026-11-26)

- First version: list, connect, disconnect, join and leave networks through the local zerotier-one HTTP API; French and English.
- One-time setup offered at the first start: installs zerotier-one from the official apt repository, starts it, copies the token (sudo password typed on the device, never stored).
- Four languages (fr, en, ja, zh), icon, store metadata.
- Verified on a CardputerZero: join, connect, disconnect and leave, with the managed IP reachable over the network.
