# ZeroTier for CardputerZero

A ZeroTier client for the [M5Stack CardputerZero](https://docs.m5stack.com/), in Rust. Same layout as [ZeroCart](../zerocart) (workspace at the root, `crates/`) and
[ZeroTag](../zerotag): three crates (`zerotier-core`, `zerotier-ui`, `zerotier-app`), a software-rendered
320x170 Famicom-style interface, a static arm64 `.deb` for the APPLaunch menu.

Inspired by [simonartt/cardputer-zerotier](https://github.com/simonartt/cardputer-zerotier) (Python, Unlicense),
no code taken from it. Like it, the app is only a front end: the ZeroTier protocol is done by the `zerotier-one`
service, which must be installed (`sudo apt install zerotier-one`).

## Differences from the original

- **No `sudo` rule.** The original runs `sudo zerotier-cli` through a `NOPASSWD` rule. Here the app speaks the
  service's local HTTP API (`127.0.0.1:9993`) itself, with your own copy of the auth token
  (`~/.zeroTierOneAuthToken`, mode 600), created by the setup the app offers at the first start (it also installs `zerotier-one` from the official ZeroTier apt repository if missing, and starts the service; you type your sudo password on the device keyboard, it is never stored). By hand: `sudo /usr/lib/zerotier-cardputer/zerotier-setup`. On Gh0st OS 0.6.0 `sudo` cannot work inside the app sandbox: type that command in the Terminal, or turn Isolation off in Settings > Apps > ZeroTier.
- No Python, Pillow or numpy: one static binary.
- Leave a network (`L`) as well as join / connect / disconnect.
- French, English, Japanese and Simplified Chinese (`F2`, shown in the top bar; the choice is kept).

`H` (or Fn+H) opens the help, a small demo: purpose, requirements, keys, the ZeroTier address of the device and the web
console, my.zerotier.com. Left/Right or Z/C change scene, `M` cuts the sound.

## Keys

`Up/Down` select · `Enter` connect · `D` disconnect (asks first; the network stays joined) · `N` join (16 hex
digits) · `L` leave (asks first) · `R` refresh · `F2` language · `Esc` exit. The list refreshes every 5 s.

## Build

```shell

mise x rust@stable -- cargo test --release
./target/release/zerotier --demo --png /tmp/demo.png   # render a screen without the device
packaging/build-deb.sh                          # from the repo root: dist/ZeroTier_<v>_rev1_arm64.deb
```

Status: 1.0.0, verified on a CardputerZero (join, connect, disconnect, leave; the managed IP answers pings).
