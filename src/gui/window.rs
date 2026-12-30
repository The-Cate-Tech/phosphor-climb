// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Dennis Walter Godowsky
use super::theme::Themer;
use super::{chat, dialogs, fight, flashui, fx, pages, work};
use adw::prelude::*;
use gtk::{gio, glib};
use phosphor_climb::days::Day;
use phosphor_climb::flash::Bank;
use phosphor_climb::game::{Game, News};
use phosphor_climb::{date_link, store, BYLINE, STAGE, VERSION};
use std::cell::{Cell, RefCell};
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::{Arc, Mutex};

pub struct Window {
    pub win: adw::ApplicationWindow,
    pub toasts: adw::ToastOverlay,
    pub nav: adw::NavigationView,
    pub stack: adw::ViewStack,
    pub themer: Themer,
    pub game: RefCell<Game>,
    pub page: [gtk::Box; 5],
    /// The drill or boss page, while one is open
    pub fight: RefCell<Option<Rc<fight::Fight>>>,
    /// Something is talking to the VM
    pub busy: Cell<bool>,
    pub narrow: Cell<bool>,
    pub fx: fx::Fx,
    pub bank: Bank,
    /// What the screen last showed, so numbers and the climber can glide to the new place
    pub shown_xp: Cell<u32>,
    pub shown_at: Cell<f64>,
    /// A model Climb started itself, and where it listens
    pub model: Arc<Mutex<Option<std::process::Child>>>,
    pub model_url: RefCell<String>,
    path: PathBuf,
    day: Cell<Day>,
    news: RefCell<Vec<News>>,
}

pub fn text(s: &str, class: &str) -> gtk::Label {
    let l = gtk::Label::builder().label(s).xalign(0.0).wrap(true).wrap_mode(gtk::pango::WrapMode::WordChar).build();
    class.split(' ').filter(|c| !c.is_empty()).for_each(|c| l.add_css_class(c));
    l
}

pub fn clear(b: &gtk::Box) {
    while let Some(c) = b.first_child() {
        b.remove(&c);
    }
}

pub fn scroller(inside: &gtk::Box) -> gtk::ScrolledWindow {
    inside.set_margin_top(20);
    inside.set_margin_bottom(28);
    inside.set_margin_start(18);
    inside.set_margin_end(18);
    let c = adw::Clamp::builder().maximum_size(940).tightening_threshold(700).child(inside).build();
    gtk::ScrolledWindow::builder().child(&c).hscrollbar_policy(gtk::PolicyType::Never).vexpand(true).build()
}

pub fn today() -> Day {
    let n = glib::DateTime::now_local().expect("the clock works");
    phosphor_climb::days::from_ymd(n.year().into(), n.month().into(), n.day_of_month().into())
}

pub fn now() -> i64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs() as i64)
}

impl Window {
    pub fn open(app: &adw::Application) -> Result<Rc<Window>, String> {
        let path = store::file();
        let (save, trouble) = store::load(&path)?;
        let fresh = save.log.is_empty() && trouble.is_none();
        let themer = Themer::install();
        themer.apply(&save.look);
        let win = adw::ApplicationWindow::builder()
            .application(app)
            .title("Phosphor Climb")
            .default_width(1000)
            .default_height(780)
            .width_request(360)
            .height_request(420)
            .build();
        let stack = adw::ViewStack::builder().vexpand(true).build();
        let page: [gtk::Box; 5] = std::array::from_fn(|_| gtk::Box::new(gtk::Orientation::Vertical, 16));
        let tabs = [
            ("climb", "Climb", "go-top-symbolic"),
            ("trail", "Trail", "view-list-symbolic"),
            ("drills", "Drills", "utilities-terminal-symbolic"),
            ("rewards", "Rewards", "starred-symbolic"),
            ("dates", "Dates", "x-office-calendar-symbolic"),
        ];
        for (b, (id, name, icon)) in page.iter().zip(tabs) {
            stack.add_titled_with_icon(&scroller(b), Some(id), name, icon);
        }
        let menu = gio::Menu::new();
        for rows in [
            &[("Flash round", "win.flash"), ("Coach", "win.coach"), ("Log study time", "win.study"), ("Your log", "win.log")][..],
            &[("Settings", "win.settings"), ("Keyboard shortcuts", "win.keys")],
            &[("Check for updates", "win.update"), ("Why this is a beta", "win.beta"), ("About Phosphor Climb", "win.about")],
        ] {
            let m = gio::Menu::new();
            rows.iter().for_each(|(l, a)| m.append(Some(l), Some(a)));
            menu.append_section(None, &m);
        }
        let header = adw::HeaderBar::new();
        header.set_title_widget(Some(&adw::ViewSwitcher::builder().stack(&stack).policy(adw::ViewSwitcherPolicy::Wide).build()));
        header.pack_end(&gtk::MenuButton::builder().icon_name("open-menu-symbolic").menu_model(&menu).primary(true).tooltip_text("Menu").build());
        let coach = gtk::Button::builder().label("Coach").tooltip_text("Chat with a model on this PC").action_name("win.coach").build();
        header.pack_start(&coach);
        let low = adw::ViewSwitcherBar::builder().stack(&stack).build();
        let view = adw::ToolbarView::new();
        view.add_top_bar(&header);
        view.set_content(Some(&stack));
        view.add_bottom_bar(&low);
        let nav = adw::NavigationView::new();
        nav.add(&adw::NavigationPage::builder().title("Phosphor Climb").tag("main").child(&view).build());

        let foot = gtk::Box::builder().spacing(8).margin_start(12).margin_end(12).margin_top(3).margin_bottom(4).build();
        let v = gtk::Button::builder()
            .label(format!("Phosphor Climb {VERSION} {STAGE}"))
            .action_name("win.beta")
            .tooltip_text("Why this is a beta")
            .build();
        v.add_css_class("flat");
        v.add_css_class("by-line");
        v.add_css_class("beta");
        let by = text(BYLINE, "by-line");
        by.set_hexpand(true);
        by.set_halign(gtk::Align::End);
        by.set_wrap(false);
        by.set_ellipsize(gtk::pango::EllipsizeMode::End);
        foot.append(&v);
        foot.append(&by);
        let whole = adw::ToolbarView::new();
        whole.set_content(Some(&nav));
        whole.add_bottom_bar(&foot);
        let toasts = adw::ToastOverlay::new();
        toasts.set_child(Some(&whole));
        let fx = fx::Fx::new();
        let over = gtk::Overlay::new();
        over.set_child(Some(&toasts));
        over.add_overlay(&fx.area);
        win.set_content(Some(&over));
        let (game, pack_trouble) = Game::open(save, &store::packs());
        let (xp, at) = (game.xp(), super::mountain::progress(&game));
        let narrow = adw::Breakpoint::new(adw::BreakpointCondition::parse("max-width: 700sp").expect("a fixed text"));
        narrow.add_setter(&low, "reveal", Some(&true.to_value()));
        narrow.add_setter(&header, "title-widget", Some(&adw::WindowTitle::new("Phosphor Climb", "").to_value()));
        win.add_breakpoint(narrow.clone());

        let w = Rc::new(Window {
            win,
            toasts,
            nav,
            stack,
            themer,
            game: RefCell::new(game),
            page,
            fight: RefCell::default(),
            busy: Cell::new(false),
            narrow: Cell::new(false),
            fx,
            bank: Bank::load(),
            shown_xp: Cell::new(xp),
            shown_at: Cell::new(at),
            model: Arc::default(),
            model_url: RefCell::default(),
            path,
            day: Cell::new(today()),
            news: RefCell::default(),
        });
        w.wire(app);
        let set = |w: &Rc<Window>, is: bool| {
            let w = Rc::downgrade(w);
            move |_: &adw::Breakpoint| {
                let w = w.clone();
                // Not while the window is still being laid out
                glib::idle_add_local_once(move || {
                    if let Some(w) = w.upgrade().filter(|w| w.narrow.replace(is) != is) {
                        w.fill();
                    }
                });
            }
        };
        narrow.connect_apply(set(&w, true));
        narrow.connect_unapply(set(&w, false));
        w.fill();
        if w.game.borrow().save.active.is_some() {
            fight::resume(&w);
        }
        if let Some(t) = trouble {
            w.tell("Starting over", &t);
        } else if fresh {
            let w2 = w.clone();
            glib::idle_add_local_once(move || dialogs::welcome(&w2));
        }
        if !pack_trouble.is_empty() {
            w.tell("A pack was left out", &pack_trouble.join("\n"));
        }
        let w2 = Rc::downgrade(&w);
        w.win.connect_close_request(move |_| {
            if let Some(w) = w2.upgrade() {
                w.stop_model();
            }
            glib::Propagation::Proceed
        });
        w.from_date();
        Ok(w)
    }

    fn wire(self: &Rc<Self>, app: &adw::Application) {
        let act = |name: &str, keys: &[&str], f: fn(&Rc<Window>)| {
            let a = gio::SimpleAction::new(name, None);
            let w = Rc::downgrade(self);
            a.connect_activate(move |_, _| {
                if let Some(w) = w.upgrade().filter(|w| w.win.visible_dialog().is_none()) {
                    f(&w);
                }
            });
            self.win.add_action(&a);
            app.set_accels_for_action(&format!("win.{name}"), keys);
        };
        act("climb", &["<Alt>1"], |w| w.go("climb"));
        act("trail", &["<Alt>2"], |w| w.go("trail"));
        act("drills", &["<Alt>3"], |w| w.go("drills"));
        act("rewards", &["<Alt>4"], |w| w.go("rewards"));
        act("dates", &["<Alt>5"], |w| w.go("dates"));
        act("flash", &["<Ctrl>f"], flashui::open);
        act("coach", &["<Ctrl>k"], chat::open);
        act("update", &[], dialogs::update);
        act("beta", &[], dialogs::beta);
        act("study", &["<Ctrl>l"], dialogs::study);
        act("log", &["<Ctrl>h"], dialogs::log);
        act("settings", &["<Ctrl>comma"], dialogs::settings);
        act("keys", &["<Ctrl>question"], dialogs::keys);
        act("about", &["F1"], dialogs::about);
        act("close", &["<Ctrl>w", "<Ctrl>q"], |w| w.win.close());
        let w = Rc::downgrade(self);
        self.stack.connect_visible_child_notify(move |s| {
            if let Some(w) = w.upgrade().filter(|_| s.visible_child_name().as_deref() == Some("dates")) {
                w.from_date();
            }
        });
        // Midnight goes by while it's open.
        let w = Rc::downgrade(self);
        glib::timeout_add_seconds_local(60, move || {
            let Some(w) = w.upgrade() else { return glib::ControlFlow::Break };
            if w.day.replace(today()) != today() {
                w.fill();
            }
            glib::ControlFlow::Continue
        });
    }

    /// Ends a model that Climb started.
    pub fn stop_model(&self) {
        if let Some(mut c) = self.model.lock().ok().and_then(|mut m| m.take()) {
            let _ = c.kill();
            let _ = c.wait();
        }
        self.model_url.borrow_mut().clear();
    }

    pub fn go(&self, page: &str) {
        self.nav.pop_to_tag("main");
        self.stack.set_visible_child_name(page);
    }

    /// Change the game, write it down, show it, and celebrate what came of it.
    pub fn change(self: &Rc<Self>, f: impl FnOnce(&mut Game, Day) -> Vec<News>) {
        let old = self.game.borrow().save.clone();
        let news = f(&mut self.game.borrow_mut(), today());
        let kept = store::save(&self.path, &self.game.borrow().save);
        if let Err(e) = kept {
            // What's on screen must be what's on disk.
            self.game.borrow_mut().save = old;
            self.fill();
            self.tell("That couldn't be saved", &format!("{e}\n\nNothing was changed."));
            return;
        }
        self.fill();
        self.celebrate(news);
    }

    pub fn celebrate(self: &Rc<Self>, news: Vec<News>) {
        for n in news.iter().filter(|n| !n.big) {
            self.say(&n.title);
        }
        let first = self.news.borrow().is_empty();
        self.news.borrow_mut().extend(news.into_iter().filter(|n| n.big));
        if first {
            self.soon();
        }
    }

    /// Once the dialog before it is really gone; otherwise the new one never gets the keyboard.
    fn soon(self: &Rc<Self>) {
        let w = self.clone();
        glib::timeout_add_local_once(std::time::Duration::from_millis(400), move || w.next_news());
    }

    fn next_news(self: &Rc<Self>) {
        let Some(n) = self.news.borrow().first().cloned() else { return };
        self.fx.burst(if n.title.contains("passed") || n.title.starts_with("RHC") { 2 } else { 1 });
        let d = adw::AlertDialog::new(Some(&n.title), Some(&n.text));
        d.add_response("ok", "Onward");
        d.set_response_appearance("ok", adw::ResponseAppearance::Suggested);
        d.set_default_response(Some("ok"));
        let w = self.clone();
        d.connect_closed(move |_| {
            if !w.news.borrow().is_empty() {
                w.news.borrow_mut().remove(0);
            }
            w.soon();
        });
        d.present(Some(&self.win));
        // The button that had the keyboard was rebuilt by fill(), and GTK doesn't move on by itself.
        glib::timeout_add_local_once(std::time::Duration::from_millis(150), move || {
            d.child_focus(gtk::DirectionType::TabForward);
        });
    }

    pub fn say(&self, t: &str) {
        self.toasts.add_toast(adw::Toast::builder().title(glib::markup_escape_text(t)).timeout(4).build());
    }

    pub fn tell(&self, head: &str, body: &str) {
        let d = adw::AlertDialog::new(Some(head), Some(body));
        d.add_response("ok", "OK");
        d.present(Some(&self.win));
    }

    pub fn open_link(&self, url: &str) {
        gtk::UriLauncher::new(url).launch(Some(&self.win), gio::Cancellable::NONE, |_| {});
    }

    pub fn fill(self: &Rc<Self>) {
        self.page.iter().for_each(clear);
        pages::climb(self, &self.page[0]);
        pages::trail(self, &self.page[1]);
        pages::drills(self, &self.page[2]);
        pages::rewards(self, &self.page[3]);
        pages::dates(self, &self.page[4]);
    }

    /// Opens Date's editor for a due date.
    pub fn to_date(self: &Rc<Self>, id: &str) {
        let g = self.game.borrow();
        let (Some(s), Some(due)) = (g.trail.step(id), g.save.due.get(id)) else { return };
        let (title, exam, day) = (s.title.clone(), s.kind == phosphor_climb::trail::Kind::Exam, due.day);
        drop(g);
        self.say("Phosphor Date has the event ready. Press Save there");
        let (w, id) = (self.clone(), id.to_string());
        work(
            move || date_link::propose(&title, day, exam),
            move |r| match r {
                Some(Ok(true)) => {
                    w.change(|g, _| {
                        if let Some(d) = g.save.due.get_mut(&id) {
                            d.in_date = true;
                        }
                        vec![]
                    });
                    w.say("It's in Phosphor Date");
                    w.from_date();
                }
                Some(Ok(false)) => w.say("Not added to Phosphor Date"),
                Some(Err(e)) => w.tell("Phosphor Date", &e),
                None => w.say("Something went wrong inside Climb. Please try again."),
            },
        );
    }

    /// A day you moved in Date moves here. Quiet when Date isn't there.
    fn from_date(self: &Rc<Self>) {
        if !self.game.borrow().save.due.values().any(|d| d.in_date) {
            return;
        }
        let w = self.clone();
        work(date_link::events, move |r| {
            let Some(Ok(events)) = r else { return };
            let mut moved = vec![];
            {
                let g = w.game.borrow();
                for (id, due) in g.save.due.iter().filter(|(_, d)| d.in_date) {
                    let Some(s) = g.trail.step(id) else { continue };
                    let same: Vec<Day> = events.iter().filter(|e| e.0 == s.title).map(|e| e.1).collect();
                    if same.len() == 1 && same[0] != due.day {
                        moved.push((id.clone(), same[0]));
                    }
                }
            }
            if !moved.is_empty() {
                w.change(|g, _| {
                    moved.iter().for_each(|(id, day)| {
                        if let Some(d) = g.save.due.get_mut(id) {
                            d.day = *day;
                        }
                    });
                    vec![]
                });
                w.say("Updated from Phosphor Date");
            }
        });
    }
}
