# ZeroTier for CardputerZero - working notes

Rust app, sibling of ../zerotag and ../zerocart (renamed from gbxflash on 2026-11-26; workspace at root, crates/ like it; canvas/font/input/fb copied from zerotag). Reference project:
simonartt/cardputer-zerotier (Python front end over zerotier-one). Created 2026-11-26.

- Talks to zerotier-one over HTTP 127.0.0.1:9993 (`X-ZT1-Auth`), see crates/zerotier-core/src/api.rs. Token: ZT_TOKEN, ~/.zeroTierOneAuthToken.
- Never add a sudoers rule; packaging/zerotier-setup is the one-time root step, run by the app through `sudo -S` (core/src/setup.rs, password typed on the device, never stored). It adds the official apt repo (download.zerotier.com, key over HTTPS, not pinned), installs zerotier-one, starts it, copies the token. Offered once at first start when zerotier-one or the token is missing; Enter on the problem screen offers it again. The store forbids maintainer scripts, hence no postinst.
- Test: `mise x rust@stable -- cargo test --release`. Screens: `target/release/zerotier --demo --png out.png`.
- Icon: ZeroStack family logo (assets/logo/zerotier.svg); tools/make_icon.py assets/images packaging renders it with rsvg-convert.

## Status 2026-11-26
- 1.0.1 released (install paths renamed for the store rules; 1.0.0 had a bad path layout). 1.0.0 released: https://github.com/sukoshi1507/zerotier (public, tag v1.0.0, .deb + zerotier-demo.mp4 in the release). Verified on a CardputerZero (all keys, managed IP reachable); 1.0.1 install, API and setup helper checked over ssh, screen not rechecked.
- Store: first submission is PR CardputerZero/packages#911 (#906 closed, failed the install-path rule: files in /usr/bin and /usr/lib must start with the package name; share code ZTCP, bin zerotier-cardputer, package zerotier-cardputer). It waits for a human maintainer; the demo video (v1.0.0 release asset) was first posted in #906 and re-posted in #911 on 2026-11-27. Later versions merge automatically.
- Next version: bump `version` in Cargo.toml AND app-builder.json, CHANGELOG, `mise x rust@stable -- packaging/build-deb.sh`, push, `gh release create vX.Y.Z <deb>`, `gh repo sync sukoshi1507/packages`, then
  `GIT_CONFIG_COUNT=1 GIT_CONFIG_KEY_0=url.https://github.com/.insteadOf GIT_CONFIG_VALUE_0=git@github.com: ~/AppBuilder/czdev publish --deb dist/<deb>` from the repo root.
- Device: ask the user for the address (never commit it). It has this .deb, zerotier-one 1.16.2 (installed by our setup) and the token in ~/.zeroTierOneAuthToken.
- Local videos (*.MOV, *.mp4) are git-ignored; IMG_2723.MOV at the root is the user's original recording.
- Ideas not done: pin the ZeroTier apt key fingerprint, support a self-hosted controller, peer view.
