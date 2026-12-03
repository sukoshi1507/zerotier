// SPDX-License-Identifier: MIT
//! The help, shown as a small demo: what ZeroTier is, what it needs, how to use it, and the address of this device.
//! Effects and timeline come from the family crate `zerostack-cardputer3d`; the scene changes fall on bar lines of its
//! demo track.

use crate::i18n::{tr, Lang, Str};
use crate::style::*;
use crate::widgets::Painter;
use crate::{Canvas, Fonts, SCREEN_H, SCREEN_W};
use zerostack_cardputer3d::cardputer::Cardputer;
use zerostack_cardputer3d::chiptune;
use zerostack_cardputer3d::demo::fx::{background, copper, fade, panel, wave_glyphs};
use zerostack_cardputer3d::demo::Timeline;
use zerostack_cardputer3d::{smooth, v3, Camera, Scene, Surface, Xf, V3};

/// Bars of each scene (their total is the length of the track).
const SCENE_BARS: [u32; 5] = [6, 6, 6, 8, 6];
pub const TIMELINE: Timeline = Timeline::new(chiptune::BPM, &SCENE_BARS);
const TITLE: usize = 0;
const WHAT: usize = 1;
const NEEDS: usize = 2;
const USE: usize = 3;
/// The web console where networks are created and devices authorised.
pub const CONSOLE: &str = "my.zerotier.com";
const SCROLL_PX_PER_S: f32 = 55.0;

/// What the help needs to know.
pub struct HelpView<'a> {
    /// Seconds since the start of the show.
    pub t: f32,
    /// The ZeroTier address of this device, when the service answers.
    pub address: Option<&'a str>,
    /// The addresses it has been given in its networks.
    pub ips: Vec<&'a str>,
}

impl Surface for Canvas {
    fn width(&self) -> i32 {
        self.w
    }
    fn height(&self) -> i32 {
        self.h
    }
    fn set(&mut self, x: i32, y: i32, c: u32) {
        Canvas::set(self, x, y, c)
    }
    fn get(&self, x: i32, y: i32) -> Option<u32> {
        Canvas::get(self, x, y)
    }
    fn fill_rect(&mut self, x: i32, y: i32, w: i32, h: i32, c: u32) {
        Canvas::fill_rect(self, x, y, w, h, c)
    }
}

fn centred(p: &mut Painter, s: &str, px: u32, bold: bool, color: u32, y: i32) {
    p.text_centered(s, px, bold, 0x000000, 1, y + 1, SCREEN_W, px as i32 + 4);
    p.text_centered(s, px, bold, color, 0, y, SCREEN_W, px as i32 + 4);
}

fn lines(p: &mut Painter, text: &str, y: i32, step: i32) {
    for (i, line) in text.lines().enumerate() {
        centred(p, line, 10, false, TEXT, y + i as i32 * step);
    }
}

/// The opening picture: the CardputerZero, modelled in 3D, exchanging packets with two machines far away.
fn network(canvas: &mut Canvas, t: f32, local: f32, kick: f32) {
    let cam = Camera { yaw: 0.0, pitch: -0.72, pivot: V3::default(), dist: 7.2, focal: 190.0, cx: 160.0, cy: 74.0 };
    let mut s = Scene::new(cam);
    // it drops into place, then sways
    let arrive = smooth(0.0, 1.6, local);
    let device = Xf { yaw: (t * 0.7).sin() * 0.45 + (1.0 - arrive) * 3.0, pitch: 0.0, roll: 0.0, pos: v3(0.0, (1.0 - arrive) * 2.5, 0.0) };
    let led = if kick > 0.4 { PRIMARY } else { 0x6b4a10 };
    Cardputer::new().led(led).with_back_edge().with_front_edge().draw(&mut s, &device);
    for side in [-1.0_f32, 1.0] {
        let away = Xf { yaw: -side * 0.45, pitch: 0.0, roll: 0.0, pos: v3(side * 3.15, 0.0, 0.3) };
        s.cuboid(v3(0.0, 0.55, 0.1), v3(1.30, 0.90, 0.10), 0x3b404a, &away);
        s.cuboid(v3(0.0, 0.0, 0.1), v3(0.16, 0.24, 0.12), 0x3b404a, &away);
        s.cuboid(v3(0.0, -0.14, 0.1), v3(0.70, 0.07, 0.40), 0x3b404a, &away);
        s.bias = 3.0; // stuck on the case
        s.cuboid(v3(0.0, 0.55, 0.03), v3(1.12, 0.72, 0.03), if kick > 0.4 { OK } else { 0x14304d }, &away);
        s.bias = 0.0;
        // three packets on their way, there on one side and back on the other
        for i in 0..3 {
            let k = (t * 0.8 + i as f32 / 3.0).fract();
            let k = if side > 0.0 { k } else { 1.0 - k };
            let pos = v3(side * (1.75 + k * 1.0), 0.5 + (k * std::f32::consts::PI).sin() * 0.55, 0.1);
            let spin = Xf { yaw: t * 3.0 + i as f32, pitch: t * 2.0, roll: 0.0, pos };
            s.cuboid(V3::default(), v3(0.17, 0.17, 0.17), if i == 0 { ACCENT } else { PRIMARY }, &spin);
        }
    }
    s.paint(canvas);
}

pub fn render(canvas: &mut Canvas, fonts: &Fonts, lang: Lang, v: &HelpView) {
    let t = v.t.rem_euclid(TIMELINE.length());
    let (scene, local) = TIMELINE.scene_at(t);
    let kick = TIMELINE.kick(t);
    match scene {
        TITLE => {
            background(canvas, t, 0.12, kick);
            network(canvas, t, local, kick);
        }
        WHAT | NEEDS | USE => {
            background(canvas, t, [0.0, 0.55, 0.8, 0.35][scene], kick);
            panel(canvas, 8, 14, SCREEN_W - 16, 108, PRIMARY);
        }
        _ => {
            background(canvas, t, 0.12, kick);
            panel(canvas, 8, 14, SCREEN_W - 16, 108, ACCENT);
        }
    }
    copper(canvas, 0, 9, t);
    Canvas::fill_rect(canvas, 0, 152, SCREEN_W, SCREEN_H - 152, BAR);
    // every scene comes out of the dark
    fade(canvas, 1.0 - local / 0.35, 0x000000);

    let s = |k: Str| tr(lang, k);
    let mut p = Painter { canvas, fonts };
    match scene {
        TITLE => {
            centred(&mut p, "ZEROTIER", 20, true, PRIMARY, 14);
            centred(&mut p, s(Str::HelpTagline), 10, false, TEXT, 108);
        }
        WHAT => {
            centred(&mut p, s(Str::HelpWhatTitle), 12, true, PRIMARY, 20);
            lines(&mut p, s(Str::HelpWhat), 46, 17);
        }
        NEEDS => {
            centred(&mut p, s(Str::HelpNeedsTitle), 12, true, PRIMARY, 20);
            lines(&mut p, s(Str::HelpNeeds), 44, 15);
        }
        USE => {
            centred(&mut p, s(Str::HelpUseTitle), 12, true, PRIMARY, 20);
            lines(&mut p, s(Str::HelpUse), 42, 15);
        }
        _ => {
            centred(&mut p, s(Str::HelpAddressTitle), 11, true, TEXT, 18);
            match v.address {
                Some(a) => centred(&mut p, a, 22, true, PRIMARY, 36),
                None => centred(&mut p, s(Str::HelpNoAddress), 11, false, DIM, 42),
            }
            if !v.ips.is_empty() {
                centred(&mut p, &v.ips.join("  "), 10, false, OK, 66);
            }
            centred(&mut p, s(Str::HelpConsole), 10, false, TEXT, 84);
            centred(&mut p, CONSOLE, 15, true, PRIMARY, 100);
        }
    }
    // the wavy scroller, in every scene
    let text = s(Str::HelpScroller);
    let advance = |c: &str| fonts.width(c, 11, true);
    let width: i32 = text.chars().map(|c| advance(&c.to_string()) + 1).sum();
    let x = SCREEN_W - ((t * SCROLL_PX_PER_S) as i32).rem_euclid(width + SCREEN_W);
    let (glyphs, _) = wave_glyphs(text, x, 130, t, 4.0, 0.0, advance);
    for g in glyphs.iter().filter(|g| g.x > -24 && g.x < SCREEN_W) {
        p.text(&g.ch, 11, true, 0x000000, g.x + 1, g.y + 1, None);
        p.text(&g.ch, 11, true, g.color, g.x, g.y, None);
    }
    centred(&mut p, s(Str::HelpKeys), 9, false, DIM, 154);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_show_lasts_as_long_as_the_track() {
        assert_eq!(TIMELINE.total_bars() as usize, chiptune::DEMO_BARS);
    }

    #[test]
    fn every_line_fits_the_screen_and_every_scene_renders() {
        for lang in [Lang::Fr, Lang::En, Lang::Ja, Lang::Zh] {
            let Ok(fonts) = Fonts::load(lang) else { return }; // skipped without Noto CJK
            let texts = [(Str::HelpTagline, 10), (Str::HelpWhat, 10), (Str::HelpNeeds, 10), (Str::HelpUse, 10), (Str::HelpConsole, 10), (Str::HelpKeys, 9)];
            for (k, px) in texts {
                for line in tr(lang, k).lines() {
                    assert!(fonts.width(line, px, false) <= SCREEN_W - 22, "{line}");
                }
            }
            let mut c = Canvas::new(SCREEN_W, SCREEN_H, 0);
            for start in TIMELINE.starts() {
                render(&mut c, &fonts, lang, &HelpView { t: start + 1.0, address: Some("abcdef0123"), ips: vec!["10.1.2.3/24"] });
                render(&mut c, &fonts, lang, &HelpView { t: start + 1.0, address: None, ips: vec![] });
            }
        }
    }
}
