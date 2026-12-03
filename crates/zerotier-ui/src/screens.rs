// SPDX-License-Identifier: MIT
//! The single screen of the app (network list) and its overlays.

use crate::i18n::{tr, Lang, Str};
use crate::style::*;
use crate::widgets::Painter;
use crate::{Canvas, Fonts, SCREEN_H, SCREEN_W};
use zerotier_core::api::{Network, Node};

/// Why the service cannot be used.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Problem {
    NotInstalled,
    NoToken,
    Unreachable,
    Denied,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Modal {
    None,
    /// Typing a network id.
    Join(String),
    /// Asking before disconnecting (`false`) or leaving (`true`) the named network.
    Confirm { leave: bool, name: String },
}

/// The password prompt of the one-time setup. The password itself never reaches the renderer: only its length.
pub struct SetupView<'a> {
    /// sudo is blocked: show the two ways out instead of the password prompt.
    pub sandboxed: bool,
    pub install: bool,
    pub password_len: usize,
    pub busy: bool,
    /// Progress while busy, the error otherwise.
    pub message: Option<&'a str>,
}

pub struct View<'a> {
    /// The help demo, when it is open: seconds since its start. It covers everything else.
    pub help: Option<f32>,
    pub setup: Option<SetupView<'a>>,
    pub lang: Lang,
    pub node: Option<&'a Node>,
    pub networks: &'a [Network],
    pub selected: usize,
    pub problem: Option<Problem>,
    pub banner: Option<(String, bool)>,
    pub modal: &'a Modal,
}

/// First visible card so that `selected` stays on screen.
pub fn first_visible(selected: usize, count: usize) -> usize {
    selected.saturating_sub(CARDS - 1).min(count.saturating_sub(CARDS))
}

/// Short tag and colour of a network status.
pub fn status_tag(n: &Network) -> (&'static str, u32) {
    match n.status.as_str() {
        "OK" if n.allow_managed => ("OK", OK),
        "OK" => ("OFF", DIM),
        "REQUESTING_CONFIGURATION" => ("REQ", PRIMARY),
        "ACCESS_DENIED" => ("DENY", ERROR),
        "NOT_FOUND" => ("404", ERROR),
        "CLIENT_TOO_OLD" => ("OLD", ERROR),
        "PORT_ERROR" => ("PORT", ERROR),
        _ => ("?", DIM),
    }
}

pub fn render(canvas: &mut Canvas, fonts: &Fonts, v: &View) {
    canvas.fill_rect(0, 0, SCREEN_W, SCREEN_H, BACKGROUND);
    let mut p = Painter { canvas, fonts };
    p.frame();
    let l = v.lang;
    if let Some(t) = v.help {
        let ips = v.networks.iter().flat_map(|n| n.addresses.iter().map(String::as_str)).take(2).collect();
        let help = crate::demo::HelpView { t, address: v.node.map(|n| n.address.as_str()), ips };
        return crate::demo::render(p.canvas, p.fonts, l, &help);
    }
    if let Some(sv) = &v.setup {
        return setup(&mut p, l, sv);
    }
    let online = v.node.is_some_and(|n| n.online);
    let addr = v.node.map(|n| n.address.as_str()).unwrap_or("");
    let state = tr(l, if online { Str::Online } else { Str::Offline });
    p.bar("ZeroTier", addr, state, online);
    p.lang_key(state, l.code());

    match (v.problem, v.networks.is_empty()) {
        (Some(pr), _) => problem(&mut p, l, pr),
        (None, true) => {
            p.text_centered(tr(l, Str::NoNetworks), 12, true, TEXT, INSET, CONTENT_TOP + 20, INNER_W, 18);
            p.text_centered(tr(l, Str::NoNetworksHint), 9, false, DIM, INSET, CONTENT_TOP + 44, INNER_W, 14);
        }
        (None, false) => cards(&mut p, l, v),
    }

    let banner = v.banner.as_ref().map(|(m, e)| (m.as_str(), *e));
    match v.modal {
        Modal::None if v.problem.is_some() => {
            let key = tr(l, Str::KeySetup);
            p.footer(&[("Ent", key), ("H", tr(l, Str::KeyHelp)), ("Esc", tr(l, Str::KeyExit))], banner);
        }
        Modal::None => {
            let hints = [
                ("Ent", tr(l, Str::KeyConnect)),
                ("D", tr(l, Str::KeyDisconnect)),
                ("N", tr(l, Str::KeyJoin)),
                ("L", tr(l, Str::KeyLeave)),
                ("H", tr(l, Str::KeyHelp)),
            ];
            p.footer(&hints, banner);
        }
        Modal::Join(id) => {
            join_box(&mut p, l, id);
            p.footer(&[("Ent", tr(l, Str::KeyOk)), ("Esc", tr(l, Str::KeyCancel))], banner);
        }
        Modal::Confirm { leave, name } => {
            let ask = tr(l, if *leave { Str::LeaveAsk } else { Str::DisconnectAsk });
            confirm_box(&mut p, ask, name);
            p.footer(&[("Y", tr(l, Str::KeyConfirm)), ("Esc", tr(l, Str::KeyCancel))], banner);
        }
    }
}

fn setup(p: &mut Painter, l: Lang, v: &SetupView) {
    let t = |s: Str| tr(l, s);
    p.bar("ZeroTier", t(Str::SetupTitle), t(Str::Offline), false);
    if v.sandboxed {
        p.paragraph(t(Str::SandboxTerminal), 10, TEXT, 14, CONTENT_TOP + 6, SCREEN_W - 28);
        p.canvas.bordered(8, 70, SCREEN_W - 16, 30, BAR, 2, ACCENT);
        p.text("sudo /usr/lib/zerotier-cardputer/", 11, true, PRIMARY, 14, 72, Some(SCREEN_W - 24));
        p.text("zerotier-setup", 11, true, PRIMARY, 14, 85, Some(SCREEN_W - 24));
        p.paragraph(t(Str::SandboxIsolation), 9, DIM, 14, 106, SCREEN_W - 28);
        p.footer(&[("Ent", t(Str::KeyRefresh)), ("Esc", t(Str::KeyCancel))], None);
        return;
    }
    let text = t(if v.install { Str::SetupInstallText } else { Str::SetupAuthText });
    p.paragraph(text, 10, TEXT, 14, CONTENT_TOP + 6, SCREEN_W - 28);
    p.text(t(Str::Password), 9, false, DIM, 14, 86, Some(SCREEN_W - 28));
    p.canvas.bordered(14, 98, SCREEN_W - 28, 18, BAR, 2, if v.busy { BORDER } else { ACCENT });
    let stars = "*".repeat(v.password_len) + if v.busy { "" } else { "_" };
    p.text(&stars, 12, true, TEXT, 20, 100, Some(SCREEN_W - 44));
    match (v.busy, v.message) {
        (true, m) => {
            p.text(t(Str::SetupBusy), 9, false, PRIMARY, 14, 119, Some(SCREEN_W - 28));
            if let Some(m) = m {
                p.text(m, 9, false, DIM, 14, 131, Some(SCREEN_W - 28));
            }
        }
        (false, Some(m)) => {
            p.text(m, 10, false, ERROR, 14, 120, Some(SCREEN_W - 28));
        }
        _ => {}
    }
    p.footer(&[("Ent", t(Str::KeyOk)), ("Esc", t(Str::KeyCancel))], None);
}

fn problem(p: &mut Painter, l: Lang, pr: Problem) {
    let (title, hint) = match pr {
        Problem::NotInstalled => (Str::NotInstalled, Str::NotInstalledHint),
        Problem::NoToken => (Str::NoToken, Str::NoTokenHint),
        Problem::Unreachable => (Str::Unreachable, Str::UnreachableHint),
        Problem::Denied => (Str::Denied, Str::DeniedHint),
    };
    p.text_centered(tr(l, title), 12, true, ERROR, INSET, CONTENT_TOP + 8, INNER_W, 18);
    p.paragraph(tr(l, hint), 9, DIM, INSET + 12, CONTENT_TOP + 34, INNER_W - 24);
}

fn cards(p: &mut Painter, l: Lang, v: &View) {
    let first = first_visible(v.selected, v.networks.len());
    for (i, n) in v.networks.iter().enumerate().skip(first).take(CARDS) {
        let y = CONTENT_TOP + 3 + (i - first) as i32 * (CARD_H + 2);
        let sel = i == v.selected;
        p.canvas.bordered(INSET + 4, y, INNER_W - 8, CARD_H, if sel { SELECTED_ROW } else { SURFACE }, 2, if sel { ACCENT } else { BORDER });
        if sel {
            p.cursor(INSET + 8, y + 10);
        }
        let name = if n.name.is_empty() { tr(l, Str::Unnamed) } else { n.name.as_str() };
        p.text(name, 12, true, TEXT, INSET + 22, y + 5, Some(INNER_W - 90));
        let (tag, color) = status_tag(n);
        p.text_right(tag, 10, true, color, INSET + 14, y + 7);
        let ip = n.addresses.first().map(String::as_str).unwrap_or(tr(l, Str::NoIp));
        p.text(ip, 11, false, if n.addresses.is_empty() { DIM } else { PRIMARY }, INSET + 22, y + 24, Some(INNER_W - 40));
        p.text(&n.nwid, 9, false, DIM, INSET + 22, y + 42, None);
    }
    // scroll marks
    if v.networks.len() > CARDS {
        let total = CARDS as i32 * (CARD_H + 2);
        let bar = (total * CARDS as i32 / v.networks.len() as i32).max(6);
        let y = CONTENT_TOP + 3 + (total - bar) * first as i32 / (v.networks.len() - CARDS) as i32;
        p.rect(SCREEN_W - INSET - 4, y, 2, bar, BORDER);
    }
}

fn modal_box(p: &mut Painter, h: i32) -> (i32, i32) {
    let (w, x, y) = (260, (SCREEN_W - 260) / 2, CONTENT_TOP + 14);
    p.canvas.bordered(x, y, w, h, BAR, 2, PRIMARY);
    (x, y)
}

fn join_box(p: &mut Painter, l: Lang, id: &str) {
    let (x, y) = modal_box(p, 84);
    p.text(tr(l, Str::JoinTitle), 12, true, TEXT, x + 10, y + 6, None);
    p.text(tr(l, Str::JoinHint), 9, false, DIM, x + 10, y + 24, None);
    // 16 cells, one per digit
    let (cw, gap) = (13, 2);
    let x0 = x + (260 - (16 * cw + 15 * gap)) / 2;
    for i in 0..16usize {
        let cx = x0 + i as i32 * (cw + gap);
        let filled = i < id.len();
        let current = i == id.len();
        p.canvas.bordered(cx, y + 44, cw, 18, SURFACE, 1, if current { ACCENT } else if filled { PRIMARY } else { BORDER });
        if let Some(c) = id.chars().nth(i) {
            p.text_centered(&c.to_string(), 11, true, TEXT, cx, y + 44, cw, 18);
        }
    }
    p.text_right(&format!("{}/16", id.len()), 9, false, DIM, SCREEN_W - (x + 260) + 10, y + 66);
}

fn confirm_box(p: &mut Painter, ask: &str, name: &str) {
    let (x, y) = modal_box(p, 56);
    p.text(ask, 11, true, TEXT, x + 10, y + 8, Some(240));
    p.text(name, 11, false, PRIMARY, x + 10, y + 30, Some(240));
}

#[cfg(test)]
mod tests {
    use super::*;

    fn net(status: &str, managed: bool) -> Network {
        Network { status: status.into(), allow_managed: managed, ..Default::default() }
    }

    #[test]
    fn scrolling_keeps_the_selection_visible() {
        assert_eq!(first_visible(0, 5), 0);
        assert_eq!(first_visible(1, 5), 0);
        assert_eq!(first_visible(2, 5), 1);
        assert_eq!(first_visible(4, 5), 3);
        assert_eq!(first_visible(0, 0), 0);
    }

    #[test]
    fn status_tags() {
        assert_eq!(status_tag(&net("OK", true)).0, "OK");
        assert_eq!(status_tag(&net("OK", false)).0, "OFF");
        assert_eq!(status_tag(&net("ACCESS_DENIED", true)).0, "DENY");
        assert_eq!(status_tag(&net("???", true)).0, "?");
    }

    #[test]
    fn every_screen_renders() {
        let (Ok(ja), Ok(zh)) = (Fonts::load(Lang::Ja), Fonts::load(Lang::Zh)) else { return }; // skipped without Noto CJK
        let node = Node { address: "abcdef0123".into(), online: true, version: "1".into() };
        let nets = vec![
            Network { nwid: "8056c2e21c000001".into(), name: "Earth".into(), status: "OK".into(), allow_managed: true, addresses: vec!["10.1.2.3/24".into()] },
            net("ACCESS_DENIED", true),
            net("REQUESTING_CONFIGURATION", true),
        ];
        let modals = [Modal::None, Modal::Join("8056c2".into()), Modal::Confirm { leave: true, name: "Earth".into() }];
        for modal in &modals {
            for problem in [None, Some(Problem::NotInstalled), Some(Problem::NoToken), Some(Problem::Unreachable), Some(Problem::Denied)] {
                for lang in [Lang::Fr, Lang::En, Lang::Ja, Lang::Zh] {
                    for list in [&nets[..], &[][..]] {
                        let v = View { help: None, setup: None, lang, node: Some(&node), networks: list, selected: 1.min(list.len().saturating_sub(1)), problem, banner: None, modal };
                        let mut c = Canvas::new(SCREEN_W, SCREEN_H, 0);
                        render(&mut c, if lang == Lang::Zh { &zh } else { &ja }, &v);
                        for (install, busy, message) in [(true, false, None), (false, true, Some("2/3 Installing zerotier-one")), (true, false, Some("Password refused"))] {
                            let v = View { help: None, setup: Some(SetupView { sandboxed: false, install, password_len: 5, busy, message }), lang, node: Some(&node), networks: list, selected: 0, problem, banner: None, modal };
                            render(&mut c, if lang == Lang::Zh { &zh } else { &ja }, &v);
                        }
                    }
                }
            }
        }
    }
}
