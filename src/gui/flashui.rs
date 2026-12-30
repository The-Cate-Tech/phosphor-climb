// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Dennis Walter Godowsky
//! A flash round: sixty seconds, four answers, keys 1 to 4.
use super::window::{now, scroller, text, Window};
use adw::prelude::*;
use gtk::glib;
use phosphor_climb::flash::{multiplier, SECONDS};
use phosphor_climb::game::{What, FLASH_CAP};
use std::cell::{Cell, RefCell};
use std::rc::Rc;

#[derive(Clone, Copy, PartialEq)]
enum State {
    Waiting,
    Asking,
    Right,
    Wrong,
    Over,
}

struct Round {
    w: Rc<Window>,
    deck: RefCell<Vec<usize>>,
    seed: Cell<u64>,
    at: Cell<usize>,
    spot: Cell<usize>,
    turn: Cell<u32>,
    left: Cell<i64>,
    state: Cell<State>,
    right: Cell<u32>,
    asked: Cell<u32>,
    combo: Cell<u32>,
    best: Cell<u32>,
    points: Cell<u32>,
    wrong: RefCell<Vec<String>>,
    fixed: RefCell<Vec<String>>,
    stack: gtk::Stack,
    timer: gtk::ProgressBar,
    score: gtk::Label,
    mult: gtk::Label,
    q: gtk::Label,
    why: gtk::Label,
    answers: [gtk::Button; 4],
    end: gtk::Box,
}

pub fn open(w: &Rc<Window>) {
    if w.win.visible_dialog().is_some() {
        return;
    }
    w.nav.pop_to_tag("main");
    let stack = gtk::Stack::builder().transition_type(gtk::StackTransitionType::Crossfade).transition_duration(180).vhomogeneous(false).build();

    let start = gtk::Box::builder()
        .orientation(gtk::Orientation::Vertical)
        .spacing(14)
        .valign(gtk::Align::Center)
        .halign(gtk::Align::Center)
        .margin_top(40)
        .build();
    let t = text("Flash round", "huge");
    t.set_halign(gtk::Align::Center);
    start.append(&t);
    let cap =
        text(&format!("{SECONDS} seconds. As many as you can.\nThree right in a row doubles the points, six triples them.\nKeys 1 to 4 answer."), "");
    cap.set_justify(gtk::Justification::Center);
    start.append(&cap);
    let best = w.game.borrow().save.flash_best;
    if best > 0 {
        let b = text(&format!("Your record: {best} points"), "xp");
        b.set_halign(gtk::Align::Center);
        start.append(&b);
    }
    let go = gtk::Button::with_label("Start");
    go.add_css_class("suggested-action");
    go.add_css_class("pill");
    go.set_halign(gtk::Align::Center);
    start.append(&go);
    stack.add_named(&start, Some("start"));

    let play = gtk::Box::new(gtk::Orientation::Vertical, 14);
    let timer = gtk::ProgressBar::builder().fraction(1.0).build();
    timer.add_css_class("bar");
    timer.add_css_class("timer");
    timer.update_property(&[gtk::accessible::Property::Label("Time left")]);
    play.append(&timer);
    let top = gtk::Box::new(gtk::Orientation::Horizontal, 12);
    let score = text("0", "xp title-2");
    score.set_hexpand(true);
    let mult = text("", "mult");
    mult.set_wrap(false);
    top.append(&score);
    top.append(&mult);
    play.append(&top);
    let q = text("", "title-3");
    q.set_margin_top(6);
    q.set_margin_bottom(6);
    play.append(&q);
    let answers: [gtk::Button; 4] = std::array::from_fn(|_| {
        let l = gtk::Label::builder().xalign(0.0).wrap(true).wrap_mode(gtk::pango::WrapMode::WordChar).build();
        let b = gtk::Button::builder().child(&l).build();
        b.add_css_class("answer");
        b
    });
    answers.iter().for_each(|b| play.append(b));
    let why = text("", "dim-label");
    why.set_margin_top(4);
    play.append(&why);
    stack.add_named(&play, Some("play"));

    let end = gtk::Box::new(gtk::Orientation::Vertical, 14);
    stack.add_named(&end, Some("end"));

    let inside = gtk::Box::new(gtk::Orientation::Vertical, 0);
    inside.append(&stack);
    let v = adw::ToolbarView::new();
    v.add_top_bar(&adw::HeaderBar::new());
    let s = scroller(&inside);
    v.set_content(Some(&s));
    let page = adw::NavigationPage::builder().title("Flash round").child(&v).build();

    let r = Rc::new(Round {
        w: w.clone(),
        deck: RefCell::default(),
        seed: Cell::new(0),
        at: Cell::new(0),
        spot: Cell::new(0),
        turn: Cell::new(0),
        left: Cell::new(0),
        state: Cell::new(State::Waiting),
        right: Cell::new(0),
        asked: Cell::new(0),
        combo: Cell::new(0),
        best: Cell::new(0),
        points: Cell::new(0),
        wrong: RefCell::default(),
        fixed: RefCell::default(),
        stack,
        timer,
        score,
        mult,
        q,
        why,
        answers,
        end,
    });
    let r2 = Rc::downgrade(&r);
    go.connect_clicked(move |_| {
        if let Some(r) = r2.upgrade() {
            begin(&r);
        }
    });
    for (n, b) in r.answers.iter().enumerate() {
        let r2 = Rc::downgrade(&r);
        b.connect_clicked(move |_| {
            if let Some(r) = r2.upgrade() {
                answer(&r, n);
            }
        });
    }
    let keys = gtk::EventControllerKey::new();
    keys.set_propagation_phase(gtk::PropagationPhase::Capture);
    let r2 = Rc::downgrade(&r);
    keys.connect_key_pressed(move |_, key, _, _| {
        let Some(r) = r2.upgrade() else { return glib::Propagation::Proceed };
        if key == gtk::gdk::Key::Escape && r.state.get() != State::Over && r.w.win.visible_dialog().is_none() {
            r.w.nav.pop();
            return glib::Propagation::Stop;
        }
        match (r.state.get(), key.to_unicode()) {
            (State::Asking, Some(c @ '1'..='4')) => answer(&r, c as usize - '1' as usize),
            (State::Wrong, _) if !matches!(key, gtk::gdk::Key::Escape | gtk::gdk::Key::Tab) => next(&r, r.turn.get()),
            _ => return glib::Propagation::Proceed,
        }
        glib::Propagation::Stop
    });
    // On the window, so the keys work wherever the keyboard focus happens to be.
    w.win.add_controller(keys.clone());
    // Walking away ends the round without a score.
    let (r2, w2) = (r.clone(), Rc::downgrade(w));
    page.connect_hidden(move |_| {
        r2.state.set(State::Over);
        if let Some(w) = w2.upgrade() {
            w.win.remove_controller(&keys);
        }
    });
    w.nav.push(&page);
    go.grab_focus();
}

fn begin(r: &Rc<Round>) {
    let seed = now() as u64 ^ (r.w.game.borrow().save.log.len() as u64) << 20;
    r.seed.set(seed);
    *r.deck.borrow_mut() = r.w.bank.deck(&r.w.game.borrow().save.flash_miss, seed);
    for c in [&r.at, &r.spot] {
        c.set(0);
    }
    for c in [&r.right, &r.asked, &r.combo, &r.best, &r.points] {
        c.set(0);
    }
    r.wrong.borrow_mut().clear();
    r.fixed.borrow_mut().clear();
    r.left.set(i64::from(SECONDS) * 1000);
    r.timer.remove_css_class("low");
    r.stack.set_visible_child_name("play");
    show(r);
    let r2 = Rc::downgrade(r);
    let turn = r.turn.get();
    let last = Cell::new(glib::monotonic_time());
    glib::timeout_add_local(std::time::Duration::from_millis(50), move || {
        let Some(r) = r2.upgrade().filter(|r| r.state.get() != State::Over && r.turn.get() >= turn) else { return glib::ControlFlow::Break };
        let t = glib::monotonic_time();
        let gone = (t - last.replace(t)) / 1000;
        // The clock rests while an explanation is on screen.
        if r.state.get() == State::Asking {
            r.left.set(r.left.get() - gone);
            r.timer.set_fraction((r.left.get() as f64 / (f64::from(SECONDS) * 1000.0)).clamp(0.0, 1.0));
            if r.left.get() < 10_000 {
                r.timer.add_css_class("low");
            }
            if r.left.get() <= 0 {
                finish(&r);
                return glib::ControlFlow::Break;
            }
        }
        glib::ControlFlow::Continue
    });
}

fn show(r: &Rc<Round>) {
    let deck = r.deck.borrow();
    let Some(card) = deck.get(r.at.get()).copied() else { return finish(r) };
    let (mixed, spot) = r.w.bank.mixed(card, r.seed.get());
    r.spot.set(spot);
    r.q.set_label(&r.w.bank.cards[card].q);
    r.why.set_label("");
    for (n, (b, a)) in r.answers.iter().zip(mixed).enumerate() {
        b.remove_css_class("right");
        b.remove_css_class("wrong");
        b.set_sensitive(true);
        if let Some(l) = b.child().and_downcast::<gtk::Label>() {
            l.set_label(&format!("{}   {a}", n + 1));
        }
    }
    // So that Space or Enter can't answer by accident. Tab still reaches the answers.
    gtk::prelude::GtkWindowExt::set_focus(&r.w.win, None::<&gtk::Widget>);
    r.state.set(State::Asking);
}

fn answer(r: &Rc<Round>, n: usize) {
    if r.state.get() != State::Asking {
        return;
    }
    let card = r.deck.borrow()[r.at.get()];
    let c = &r.w.bank.cards[card];
    r.asked.set(r.asked.get() + 1);
    r.answers[r.spot.get()].add_css_class("right");
    let turn = r.turn.get() + 1;
    r.turn.set(turn);
    let wait = if n == r.spot.get() {
        r.right.set(r.right.get() + 1);
        r.combo.set(r.combo.get() + 1);
        r.best.set(r.best.get().max(r.combo.get()));
        let m = multiplier(r.combo.get());
        r.points.set(r.points.get() + 10 * m);
        if r.w.game.borrow().save.flash_miss.contains_key(&c.id) {
            r.fixed.borrow_mut().push(c.id.clone());
        }
        r.state.set(State::Right);
        r.mult.set_label(&if m > 1 { format!("\u{d7}{m}") } else { String::new() });
        if matches!(r.combo.get(), 3 | 6) {
            // Start the animation again for the new multiplier.
            r.mult.remove_css_class("pop");
            let l = r.mult.clone();
            glib::idle_add_local_once(move || l.add_css_class("pop"));
        }
        380
    } else {
        r.combo.set(0);
        r.mult.set_label("");
        r.answers[n].add_css_class("wrong");
        r.wrong.borrow_mut().push(c.id.clone());
        r.why.set_label(&format!("{}\n\nAny key goes on.", c.why));
        r.state.set(State::Wrong);
        6000
    };
    r.score.set_label(&r.points.get().to_string());
    let r2 = Rc::downgrade(r);
    glib::timeout_add_local_once(std::time::Duration::from_millis(wait), move || {
        if let Some(r) = r2.upgrade() {
            next(&r, turn);
        }
    });
}

/// Goes on, unless something else already did.
fn next(r: &Rc<Round>, turn: u32) {
    if r.turn.get() != turn || !matches!(r.state.get(), State::Right | State::Wrong) {
        return;
    }
    r.turn.set(turn + 1);
    r.at.set(r.at.get() + 1);
    show(r);
}

fn finish(r: &Rc<Round>) {
    if r.state.replace(State::Over) == State::Over {
        return;
    }
    r.turn.set(r.turn.get() + 1);
    let (right, asked, best, points) = (r.right.get(), r.asked.get(), r.best.get(), r.points.get());
    let record = points > r.w.game.borrow().save.flash_best;
    let (wrong, fixed) = (r.wrong.borrow().clone(), r.fixed.borrow().clone());
    r.w.change(|g, t| g.flash_done(right, asked, best, points, &wrong, &fixed, t));
    let got = r.w.game.borrow().save.log.iter().rev().find(|e| e.what == What::Flash).map_or(0, |e| e.xp);
    if record && asked > 0 {
        r.w.fx.burst(1);
    }
    super::window::clear(&r.end);
    let head = text(
        if asked == 0 {
            "Time's up"
        } else if record {
            "A new record"
        } else {
            "Time's up"
        },
        "huge",
    );
    r.end.append(&head);
    let pts = text("0 points", "xp title-1");
    r.end.append(&pts);
    let p2 = pts.clone();
    super::fx::count(&pts, 0.0, f64::from(points), move |v| p2.set_label(&format!("{} points", v.round() as u32)));
    r.end.append(&text(&format!("{right} right of {asked}. Best combo: {best}."), "big"));
    r.end.append(&text(
        &if asked == 0 {
            "Nothing answered, nothing lost.".to_string()
        } else if got < points {
            format!("+{got} XP. Flash rounds pay up to {FLASH_CAP} XP a day; the rest of today's are for practice and quests.")
        } else {
            format!("+{got} XP")
        },
        "",
    ));
    let row = gtk::Box::builder().spacing(10).margin_top(4).build();
    let again = gtk::Button::with_label("Again");
    again.add_css_class("suggested-action");
    let done = gtk::Button::with_label("Done");
    row.append(&again);
    row.append(&done);
    r.end.append(&row);
    if !wrong.is_empty() {
        r.end.append(&text("WORTH ANOTHER LOOK", "section"));
        let bank = &r.w.bank;
        for id in wrong.iter().take(12) {
            let Some(c) = bank.cards.iter().find(|c| &c.id == id) else { continue };
            let t = gtk::Box::new(gtk::Orientation::Vertical, 4);
            t.add_css_class("tile");
            t.append(&text(&c.q, ""));
            let a = text(&c.a[0], "code command");
            a.set_selectable(true);
            a.set_focusable(false);
            t.append(&a);
            t.append(&text(&c.why, "dim-label"));
            r.end.append(&t);
        }
        r.end.append(&text("These come back sooner in your next rounds.", "dim-label"));
    }
    let r2 = Rc::downgrade(r);
    again.connect_clicked(move |_| {
        if let Some(r) = r2.upgrade() {
            r.state.set(State::Waiting);
            begin(&r);
        }
    });
    let w = Rc::downgrade(&r.w);
    done.connect_clicked(move |_| {
        if let Some(w) = w.upgrade() {
            w.nav.pop_to_tag("main");
        }
    });
    r.stack.set_visible_child_name("end");
    again.grab_focus();
}
