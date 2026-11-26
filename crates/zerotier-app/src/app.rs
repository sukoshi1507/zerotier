// SPDX-License-Identifier: MIT
//! Application state: the network list, the keys and the periodic refresh. Generic over the service so the tests
//! drive it with a fake.

use std::time::{Duration, Instant};
use zerotier_core::api::{valid_nwid, Error, Network, Node, ZeroTier};
use zerotier_core::input::Key;
use zerotier_core::setup::{self, SetupJob, Status as SetupStatus};
use zeroize::Zeroize;
use zerotier_ui::i18n::{tr, Lang, Str};
use zerotier_ui::screens::{Modal, Problem, SetupView, View};

pub const REFRESH: Duration = Duration::from_secs(5);
pub const BANNER: Duration = Duration::from_secs(3);

/// The one-time setup prompt (install / start the service, copy the token).
struct Setup {
    install: bool,
    password: String,
    job: Option<SetupJob>,
    message: Option<String>,
}

pub type Connect<Z> = Box<dyn Fn() -> Result<Z, Error>>;

pub struct App<Z: ZeroTier> {
    connect: Connect<Z>,
    setup: Option<Setup>,
    /// The setup is proposed by itself once; after that only on Enter from the problem screen.
    offered: bool,
    api: Result<Z, Error>,
    pub lang: Lang,
    pub node: Option<Node>,
    pub networks: Vec<Network>,
    pub selected: usize,
    pub problem: Option<Problem>,
    pub modal: Modal,
    banner: Option<(String, bool, Instant)>,
    last_refresh: Option<Instant>,
    dirty: bool,
    pub want_quit: bool,
}

fn problem_of(e: &Error) -> Option<Problem> {
    match e {
        Error::NotInstalled => Some(Problem::NotInstalled),
        Error::NoToken => Some(Problem::NoToken),
        Error::Unreachable => Some(Problem::Unreachable),
        Error::Denied => Some(Problem::Denied),
        _ => None,
    }
}

impl<Z: ZeroTier> App<Z> {
    pub fn new(connect: Connect<Z>, lang: Lang) -> Self {
        Self {
            api: connect(),
            connect,
            setup: None,
            offered: false,
            lang,
            node: None,
            networks: Vec::new(),
            selected: 0,
            problem: None,
            modal: Modal::None,
            banner: None,
            last_refresh: None,
            dirty: true,
            want_quit: false,
        }
    }

    pub fn take_dirty(&mut self) -> bool {
        std::mem::take(&mut self.dirty)
    }

    pub fn view(&self, now: Instant) -> View<'_> {
        View {
            setup: self.setup.as_ref().map(|s| SetupView {
                install: s.install,
                password_len: s.password.chars().count(),
                busy: s.job.is_some(),
                message: s.job.as_ref().map(|j| j.last_line.as_str()).filter(|l| !l.is_empty()).or(s.message.as_deref()),
            }),
            lang: self.lang,
            node: self.node.as_ref(),
            networks: &self.networks,
            selected: self.selected,
            problem: self.problem,
            banner: self.banner.as_ref().filter(|b| now.duration_since(b.2) < BANNER).map(|b| (b.0.clone(), b.1)),
            modal: &self.modal,
        }
    }

    fn say(&mut self, msg: &str, error: bool, now: Instant) {
        self.banner = Some((msg.to_owned(), error, now));
        self.dirty = true;
    }

    /// Reads the service state. Errors that mean "the service cannot be used" become a screen, others a banner.
    pub fn refresh(&mut self, now: Instant) {
        self.last_refresh = Some(now);
        let result = match &self.api {
            Ok(api) => api.node().and_then(|n| api.networks().map(|l| (n, l))),
            Err(e) => Err(e.clone()),
        };
        let before = (self.node.clone(), self.networks.clone(), self.problem);
        match result {
            Ok((node, list)) => {
                self.node = Some(node);
                self.networks = list;
                self.problem = None;
                self.selected = self.selected.min(self.networks.len().saturating_sub(1));
            }
            Err(e) => match problem_of(&e) {
                Some(p) => {
                    self.problem = Some(p);
                    self.node = None;
                    self.networks.clear();
                    if !self.offered && matches!(p, Problem::NotInstalled | Problem::NoToken) {
                        self.offered = true;
                        self.open_setup();
                    }
                }
                None => self.say(&e.to_string(), true, now),
            },
        }
        if before != (self.node.clone(), self.networks.clone(), self.problem) {
            self.dirty = true;
        }
    }

    fn open_setup(&mut self) {
        self.setup = Some(Setup { install: self.problem == Some(Problem::NotInstalled), password: String::new(), job: None, message: None });
        self.dirty = true;
    }

    fn close_setup(&mut self) {
        if let Some(mut s) = self.setup.take() {
            s.password.zeroize();
        }
        self.dirty = true;
    }

    fn poll_setup(&mut self, now: Instant) {
        let Some(s) = self.setup.as_mut() else { return };
        let Some(job) = s.job.as_mut() else { return };
        if job.poll() {
            self.dirty = true;
        }
        let Some(result) = job.result.clone() else { return };
        s.job = None;
        match result.status {
            SetupStatus::Ok => {
                self.close_setup();
                self.api = (self.connect)();
                self.say(tr(self.lang, Str::SetupDone), false, now);
                self.refresh(now);
            }
            SetupStatus::PasswordRefused => s.message = Some(tr(self.lang, Str::BadPassword).to_owned()),
            SetupStatus::Failed => s.message = Some(result.message),
        }
        self.dirty = true;
    }

    fn on_setup_key(&mut self, key: Key) {
        let Some(s) = self.setup.as_mut() else { return };
        if s.job.is_some() {
            return; // running: nothing to type, and cancelling would leave a half-installed service
        }
        match key {
            Key::Esc => self.close_setup(),
            Key::Backspace => {
                s.password.pop();
            }
            Key::Char(c) if (' '..='~').contains(&c) && s.password.len() < 64 => s.password.push(c),
            Key::Enter => {
                s.message = None;
                s.job = Some(setup::start(&mut s.password)); // wipes the password
            }
            _ => {}
        }
    }

    pub fn tick(&mut self, now: Instant) {
        self.poll_setup(now);
        if self.setup.is_some() {
            return;
        }
        if self.last_refresh.map_or(true, |t| now.duration_since(t) >= REFRESH) && self.modal == Modal::None {
            self.refresh(now);
        }
        if self.banner.as_ref().is_some_and(|b| now.duration_since(b.2) >= BANNER) {
            self.banner = None;
            self.dirty = true;
        }
    }

    fn current(&self) -> Option<&Network> {
        self.networks.get(self.selected)
    }

    fn run(&mut self, now: Instant, ok: Str, f: impl FnOnce(&Z) -> Result<(), Error>) {
        let result = match &self.api {
            Ok(api) => f(api),
            Err(e) => Err(e.clone()),
        };
        match result {
            Ok(()) => {
                self.say(tr(self.lang, ok), false, now);
                self.refresh(now);
            }
            Err(Error::BadNetworkId) => self.say(tr(self.lang, Str::BadId), true, now),
            Err(e) => self.say(&e.to_string(), true, now),
        }
    }

    pub fn on_key(&mut self, key: Key, now: Instant) {
        self.dirty = true;
        if self.setup.is_some() {
            return self.on_setup_key(key);
        }
        match self.modal.clone() {
            Modal::None => self.on_list_key(key, now),
            Modal::Join(mut id) => match key {
                Key::Esc => self.modal = Modal::None,
                Key::Backspace => {
                    id.pop();
                    self.modal = Modal::Join(id);
                }
                Key::Char(c) if c.is_ascii_hexdigit() && id.len() < 16 => {
                    id.push(c.to_ascii_lowercase());
                    self.modal = Modal::Join(id);
                }
                Key::Enter => {
                    if valid_nwid(&id) {
                        self.modal = Modal::None;
                        self.run(now, Str::Joined, |api| api.join(&id));
                    } else {
                        self.say(tr(self.lang, Str::BadId), true, now);
                    }
                }
                _ => {}
            },
            Modal::Confirm { leave, .. } => match key {
                Key::Esc | Key::Char('n') | Key::Char('N') => self.modal = Modal::None,
                Key::Enter | Key::Char('y') | Key::Char('Y') | Key::Char('o') | Key::Char('O') => {
                    self.modal = Modal::None;
                    if let Some(nwid) = self.current().map(|n| n.nwid.clone()) {
                        if leave {
                            self.run(now, Str::Left, |api| api.leave(&nwid));
                        } else {
                            self.run(now, Str::Disconnected, |api| api.set_managed(&nwid, false));
                        }
                    }
                }
                _ => {}
            },
        }
    }

    fn on_list_key(&mut self, key: Key, now: Instant) {
        let name = |n: &Network| if n.name.is_empty() { n.nwid.clone() } else { n.name.clone() };
        match key {
            Key::Esc => self.want_quit = true,
            Key::Enter if self.problem.is_some() => self.open_setup(),
            Key::Up => self.selected = self.selected.saturating_sub(1),
            Key::Down => self.selected = (self.selected + 1).min(self.networks.len().saturating_sub(1)),
            Key::F2 => self.lang = self.lang.next(),
            Key::Char('r') | Key::Char('R') => self.refresh(now),
            Key::Char('n') | Key::Char('N') => self.modal = Modal::Join(String::new()),
            Key::Enter | Key::Char('c') | Key::Char('C') => {
                if let Some(nwid) = self.current().map(|n| n.nwid.clone()) {
                    self.run(now, Str::Connected, |api| api.set_managed(&nwid, true));
                }
            }
            Key::Char('d') | Key::Char('D') => {
                if let Some(n) = self.current() {
                    self.modal = Modal::Confirm { leave: false, name: name(n) };
                }
            }
            Key::Char('l') | Key::Char('L') => {
                if let Some(n) = self.current() {
                    self.modal = Modal::Confirm { leave: true, name: name(n) };
                }
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    #[derive(Default)]
    struct Fake {
        nets: RefCell<Vec<Network>>,
    }

    impl ZeroTier for Fake {
        fn node(&self) -> Result<Node, Error> {
            Ok(Node { address: "aa".into(), online: true, version: "1".into() })
        }
        fn networks(&self) -> Result<Vec<Network>, Error> {
            Ok(self.nets.borrow().clone())
        }
        fn set_managed(&self, nwid: &str, allow: bool) -> Result<(), Error> {
            self.nets.borrow_mut().iter_mut().filter(|n| n.nwid == nwid).for_each(|n| n.allow_managed = allow);
            Ok(())
        }
        fn join(&self, nwid: &str) -> Result<(), Error> {
            self.nets.borrow_mut().push(Network { nwid: nwid.into(), allow_managed: true, status: "OK".into(), ..Default::default() });
            Ok(())
        }
        fn leave(&self, nwid: &str) -> Result<(), Error> {
            self.nets.borrow_mut().retain(|n| n.nwid != nwid);
            Ok(())
        }
    }

    fn type_id(app: &mut App<Fake>, id: &str, now: Instant) {
        for c in id.chars() {
            app.on_key(Key::Char(c.to_ascii_uppercase()), now);
        }
    }

    #[test]
    fn join_disconnect_reconnect_leave() {
        let now = Instant::now();
        let mut app = App::new(Box::new(|| Ok(Fake::default())), Lang::En);
        app.tick(now);
        assert!(app.networks.is_empty() && app.problem.is_none());

        app.on_key(Key::Char('n'), now);
        type_id(&mut app, "8056C2E21C0000011", now); // the 17th digit is ignored
        assert_eq!(app.modal, Modal::Join("8056c2e21c000001".into()));
        app.on_key(Key::Enter, now);
        assert_eq!(app.networks.len(), 1);
        assert_eq!(app.modal, Modal::None);

        app.on_key(Key::Char('d'), now);
        assert!(matches!(app.modal, Modal::Confirm { leave: false, .. }));
        app.on_key(Key::Enter, now);
        assert!(!app.networks[0].allow_managed);

        app.on_key(Key::Enter, now); // reconnect
        assert!(app.networks[0].allow_managed);

        app.on_key(Key::Char('l'), now);
        app.on_key(Key::Esc, now); // cancel keeps it
        assert_eq!(app.networks.len(), 1);
        app.on_key(Key::Char('l'), now);
        app.on_key(Key::Char('y'), now);
        assert!(app.networks.is_empty());
    }

    #[test]
    fn short_id_is_refused() {
        let now = Instant::now();
        let mut app = App::new(Box::new(|| Ok(Fake::default())), Lang::Fr);
        app.on_key(Key::Char('n'), now);
        type_id(&mut app, "abc", now);
        app.on_key(Key::Enter, now);
        assert!(matches!(app.modal, Modal::Join(_)));
        assert!(app.view(now).banner.is_some_and(|b| b.1));
    }

    #[test]
    fn missing_token_shows_a_problem_and_esc_quits() {
        let now = Instant::now();
        let mut app: App<Fake> = App::new(Box::new(|| Err(Error::NoToken)), Lang::En);
        app.tick(now);
        assert_eq!(app.problem, Some(Problem::NoToken));
        assert!(app.view(now).setup.is_some(), "the setup is offered at the first start");
        app.on_key(Key::Esc, now); // skip it
        assert!(app.view(now).setup.is_none() && !app.want_quit);
        app.tick(now + REFRESH);
        assert!(app.view(now).setup.is_none(), "offered only once");
        app.on_key(Key::Enter, now); // asks again on demand
        assert!(app.view(now).setup.is_some());
        app.on_key(Key::Esc, now);
        app.on_key(Key::Esc, now);
        assert!(app.want_quit);
    }

    #[test]
    fn selection_stays_in_range() {
        let now = Instant::now();
        let shared = std::rc::Rc::new(Fake::default());
        for i in 0..3 {
            shared.join(&format!("{i:016x}")).unwrap();
        }
        let mut app = App::new(Box::new(move || Ok(Fake { nets: RefCell::new(shared.nets.borrow().clone()) })), Lang::En);
        app.tick(now);
        for _ in 0..5 {
            app.on_key(Key::Down, now);
        }
        assert_eq!(app.selected, 2);
        app.on_key(Key::Up, now);
        assert_eq!(app.selected, 1);
    }

    #[test]
    fn setup_not_installed_then_password_prompt_hides_the_password() {
        let now = Instant::now();
        let mut app: App<Fake> = App::new(Box::new(|| Err(Error::NotInstalled)), Lang::En);
        app.tick(now);
        assert_eq!(app.problem, Some(Problem::NotInstalled));
        let v = app.view(now);
        let sv = v.setup.expect("offered");
        assert!(sv.install && !sv.busy && sv.password_len == 0);
        for c in "pw1".chars() {
            app.on_key(Key::Char(c), now);
        }
        assert_eq!(app.view(now).setup.unwrap().password_len, 3);
        app.on_key(Key::Backspace, now);
        assert_eq!(app.view(now).setup.unwrap().password_len, 2);
    }
}
