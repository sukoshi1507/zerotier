# Changelog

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
