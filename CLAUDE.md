# ZeroTier for CardputerZero - working notes

Rust app, sibling of ../zerotag and ../zerocart (renamed from gbxflash on 2026-11-26; workspace at root, crates/ like it; canvas/font/input/fb copied from zerotag). Reference project:
simonartt/cardputer-zerotier (Python front end over zerotier-one). Created 2026-11-26.

- Talks to zerotier-one over HTTP 127.0.0.1:9993 (`X-ZT1-Auth`), see crates/zerotier-core/src/api.rs. Token: ZT_TOKEN, ~/.zeroTierOneAuthToken.
- Never add a sudoers rule; packaging/zerotier-setup is the one-time root step, run by the app through `sudo -S` (core/src/setup.rs, password typed on the device, never stored). It adds the official apt repo (download.zerotier.com, key over HTTPS, not pinned), installs zerotier-one, starts it, copies the token. Offered once at first start when zerotier-one or the token is missing; Enter on the problem screen offers it again. The store forbids maintainer scripts, hence no postinst.
- Test: `mise x rust@stable -- cargo test --release`. Screens: `target/release/zerotier --demo --png out.png`.
- Icon: tools/make_icon.py assets/images packaging (cartridge, amber triforce). TODO: run on the device, screenshots, app-builder.json + store submission, answers for a self-hosted controller (not needed yet).
