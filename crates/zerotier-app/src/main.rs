// SPDX-License-Identifier: MIT
//! ZeroTier client for the CardputerZero.
//!
//!   zerotier [--png OUT.png] [--demo]
//!
//! `--png` renders the first frame to a file and exits (no display, no keyboard); `--demo` uses sample networks
//! instead of the service, to check the screens on a machine without ZeroTier.

mod app;
mod fb;
mod gh0st;
mod settings;

use zerostack_cardputer3d::chiptune::{self, Track};
use zerostack_cardputer3d::player::Player;
use zerotier_ui::demo::TIMELINE;
use app::App;
use std::path::{Path, PathBuf};
use std::time::Instant;
use zerotier_core::api::{Error, LocalApi, Network, Node, ZeroTier};
use zerotier_core::input::{KeyRouter, Keypad, Routed};
use zerotier_ui::{screens, Canvas, Fonts, Lang, SCREEN_H, SCREEN_W};

/// Sample data for `--demo`.
struct Demo;

impl ZeroTier for Demo {
    fn node(&self) -> Result<Node, Error> {
        Ok(Node { address: "a1b2c3d4e5".into(), online: true, version: "1.14.2".into() })
    }
    fn networks(&self) -> Result<Vec<Network>, Error> {
        let n = |id: &str, name: &str, st: &str, ip: &[&str]| Network {
            nwid: id.into(),
            name: name.into(),
            status: st.into(),
            allow_managed: true,
            addresses: ip.iter().map(|s| s.to_string()).collect(),
        };
        Ok(vec![
            n("8056c2e21c000001", "Earth", "OK", &["10.147.17.5/24"]),
            n("a09acf0233deadbe", "Home lab", "ACCESS_DENIED", &[]),
            n("1d71939404abcdef", "Friends", "REQUESTING_CONFIGURATION", &[]),
        ])
    }
    fn set_managed(&self, _: &str, _: bool) -> Result<(), Error> { Ok(()) }
    fn join(&self, _: &str) -> Result<(), Error> { Ok(()) }
    fn leave(&self, _: &str) -> Result<(), Error> { Ok(()) }
}

fn arg_value(args: &[String], name: &str) -> Option<String> {
    args.iter().position(|a| a == name).and_then(|i| args.get(i + 1)).cloned()
}

fn lang_from_env() -> Lang {
    Lang::from_code(&std::env::var("LANG").unwrap_or_default())
}

fn fail(msg: &str) -> ! {
    eprintln!("zerotier: {msg}");
    std::process::exit(1)
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let home = PathBuf::from(std::env::var_os("HOME").unwrap_or_else(|| "/tmp".into()));
    let lang = settings::lang_file().and_then(|p| settings::load_lang(&p)).unwrap_or_else(lang_from_env);
    if args.iter().any(|a| a == "--demo") {
        run(Box::new(|| Ok(Demo)), lang, &args);
    } else {
        run(Box::new(move || LocalApi::discover(&home)), lang, &args);
    }
}

fn run<Z: ZeroTier>(connect: app::Connect<Z>, lang: Lang, args: &[String]) {
    let mut fonts = Fonts::load(lang).unwrap_or_else(|e| fail(&e));
    let mut app = App::new(connect, lang);
    // `--sandbox`: shows the sandbox screens on a PC.
    app.sandboxed = args.iter().any(|a| a == "--sandbox") || zerotier_core::setup::no_new_privs();
    let mut canvas = Canvas::new(SCREEN_W, SCREEN_H, 0);
    let mut saved_lang = app.lang;
    let now = Instant::now();
    app.tick(now);
    // `--help-at SECONDS`: opens the help demo at that instant (screenshots).
    if let Some(t) = arg_value(args, "--help-at").and_then(|s| s.parse().ok()) {
        app.open_help(now, t);
    }

    if let Some(out) = arg_value(args, "--png") {
        screens::render(&mut canvas, &fonts, &app.view(now));
        let r = zerotier_core::screenshot::write_png(Path::new(&out), &canvas.to_rgba(), SCREEN_W as u32, SCREEN_H as u32);
        if let Err(e) = r {
            fail(&e);
        }
        return;
    }

    let framebuffer = fb::Framebuffer::open(SCREEN_W as usize, SCREEN_H as usize).unwrap_or_else(|e| fail(&e));
    let mut keypads = Keypad::discover();
    if keypads.is_empty() {
        eprintln!("zerotier: no keyboard found in /dev/input (the screen still works)");
    }
    let mut router = KeyRouter::default();
    // The music of the help demo, and the scene jump it was started after.
    let mut sound: Option<(u32, Player)> = None;
    gh0st::catch_signals();
    let mut shell = gh0st::Shell::new(Instant::now());
    while !app.want_quit && !gh0st::quit_requested() {
        let now = Instant::now();
        if shell.follow(now, &mut keypads, &mut router, Keypad::discover) == Some(gh0st::Change::Resume) {
            framebuffer.invalidate();
        }
        for kp in &mut keypads {
            for ev in kp.poll() {
                shell.touch(now);
                for r in router.on_event(ev, now) {
                    if let Routed::Down(key) = r {
                        app.on_key(key, now);
                    }
                }
            }
        }
        app.tick(now);
        shell.link.awake(app.keeps_awake(now));
        match app.help_time(now).filter(|_| !app.muted && !shell.behind) {
            Some(t) if sound.as_ref().map(|s| s.0) != Some(app.help_jumps()) => {
                drop(sound.take()); // the old player goes first
                let offset = t.rem_euclid(TIMELINE.length());
                let player = Player::lazy(|| chiptune::pcm(Track::Demo), chiptune::RATE, offset);
                sound = Some((app.help_jumps(), player));
            }
            Some(_) => {}
            None => sound = None,
        }
        if app.lang != saved_lang {
            saved_lang = app.lang;
            if let Some(Err(e)) = settings::lang_file().map(|p| settings::save_lang(&p, saved_lang)) {
                eprintln!("zerotier: the language could not be saved: {e}");
            }
        }
        if !fonts.serves(app.lang) {
            if let Ok(f) = Fonts::load(app.lang) {
                fonts = f;
            }
        }
        if shell.frame(app.take_dirty(), now) {
            screens::render(&mut canvas, &fonts, &app.view(now));
            if let Err(e) = framebuffer.present(&canvas) {
                eprintln!("zerotier: framebuffer: {e}");
            }
        }
        shell.sleep(keypads.iter().map(Keypad::fd), now);
    }
}
