// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Dennis Walter Godowsky
//! The five pages. Rebuilt whole after every change; there isn't much of them.
use super::window::{text, today, Window};
use super::{dialogs, fight, mountain};
use adw::prelude::*;
use phosphor_climb::days;
use phosphor_climb::game::{hours, Game, BADGES, RANKS};
use phosphor_climb::trail::{Kind, Route, Step};
use std::rc::Rc;

fn button(label: &str, class: &str, w: &Rc<Window>, f: impl Fn(&Rc<Window>) + 'static) -> gtk::Button {
    let b = gtk::Button::builder().label(label).valign(gtk::Align::Center).build();
    class.split(' ').filter(|c| !c.is_empty()).for_each(|c| b.add_css_class(c));
    let w = Rc::downgrade(w);
    b.connect_clicked(move |_| {
        if let Some(w) = w.upgrade() {
            f(&w);
        }
    });
    b
}

fn bar(part: f64, what: &str) -> gtk::ProgressBar {
    let p = gtk::ProgressBar::builder().fraction(part.clamp(0.0, 1.0)).valign(gtk::Align::Center).build();
    p.add_css_class("bar");
    p.update_property(&[gtk::accessible::Property::Label(what)]);
    p
}

fn tile(on: bool) -> gtk::Box {
    let b = gtk::Box::new(gtk::Orientation::Vertical, 8);
    b.add_css_class("tile");
    if on {
        b.add_css_class("on");
    }
    b
}

fn grid(columns: u32) -> gtk::FlowBox {
    gtk::FlowBox::builder()
        .selection_mode(gtk::SelectionMode::None)
        .homogeneous(true)
        .column_spacing(12)
        .row_spacing(12)
        .min_children_per_line(1)
        .max_children_per_line(columns)
        .build()
}

fn put(f: &gtk::FlowBox, child: &gtk::Box) {
    f.append(&gtk::FlowBoxChild::builder().child(child).focusable(false).build());
}

fn row(title: &str, sub: &str) -> adw::ActionRow {
    let r = adw::ActionRow::builder().use_markup(false).title(title).subtitle(sub).build();
    r.set_title_lines(0);
    r.set_subtitle_lines(0);
    r
}

fn group(title: &str, about: &str) -> adw::PreferencesGroup {
    adw::PreferencesGroup::builder().title(gtk::glib::markup_escape_text(title)).description(gtk::glib::markup_escape_text(about)).build()
}

fn mark(done: bool) -> gtk::Image {
    let i = gtk::Image::from_icon_name(if done { "object-select-symbolic" } else { "media-record-symbolic" });
    if done {
        i.add_css_class("good")
    } else {
        i.set_opacity(0.25)
    }
    i
}

pub fn climb(w: &Rc<Window>, b: &gtk::Box) {
    let g = w.game.borrow();
    let now = today();
    let (n, name, from, to) = g.rank();
    let xp = g.xp();

    let area = gtk::DrawingArea::builder().content_height(230).hexpand(true).build();
    area.set_accessible_role(gtk::AccessibleRole::Img);
    let (d, of) = (
        g.trail.camps.iter().filter(|c| c.route == Route::Main).map(|c| g.camp(&c.id).0).sum::<usize>(),
        g.trail.camps.iter().filter(|c| c.route == Route::Main).map(|c| g.camp(&c.id).1).sum::<usize>(),
    );
    area.update_property(&[gtk::accessible::Property::Label(&format!("The route to the summit. {d} of {of} steps done."))]);
    let ww = Rc::downgrade(w);
    area.set_draw_func(move |a, c, x, y| {
        if let Some(w) = ww.upgrade() {
            mountain::draw(a, c, x, y, &w.game.borrow());
        }
    });
    b.append(&area);

    let head = gtk::Box::new(gtk::Orientation::Horizontal, 12);
    let left = gtk::Box::new(gtk::Orientation::Vertical, 0);
    left.set_hexpand(true);
    left.append(&text(&format!("RANK {n} OF {}", RANKS.len()), "section"));
    left.append(&text(name, "huge"));
    head.append(&left);
    let x = text(&format!("{xp} XP"), "xp title-2");
    x.set_valign(gtk::Align::End);
    x.set_wrap(false);
    head.append(&x);
    b.append(&head);
    if let Some(to) = to {
        b.append(&bar(f64::from(xp - from) / f64::from(to - from), "Progress to the next rank"));
        b.append(&text(&format!("{} XP to {}", to - xp, RANKS[n].1), "dim-label"));
    }

    let f = gtk::Box::builder()
        .spacing(12)
        .homogeneous(!w.narrow.get())
        .orientation(if w.narrow.get() { gtk::Orientation::Vertical } else { gtk::Orientation::Horizontal })
        .build();
    // Next step
    let t = tile(true);
    t.append(&text("NEXT STEP", "section"));
    match g.next() {
        Some(s) => {
            t.append(&text(&s.title, "big"));
            let id = s.id.clone();
            let go = button("Open", "suggested-action", w, move |w| dialogs::step(w, &id));
            go.set_halign(gtk::Align::Start);
            go.set_valign(gtk::Align::End);
            go.set_vexpand(true);
            t.append(&go);
        }
        None => t.append(&text("You're at the top. Try a side route or another peak.", "big")),
    }
    f.append(&t);
    // The week
    let week = days::week(now);
    let (m, goal, s) = (g.week_minutes(week), g.goal(week), g.streak(now));
    let off = g.save.off.contains(&week);
    let t = tile(false);
    t.append(&text("THIS WEEK", "section"));
    t.append(&text(&if off { "Taking it off".to_string() } else { format!("{} of {}", hours(m), hours(goal)) }, "big"));
    t.append(&bar(if off { 0.0 } else { m as f64 / goal as f64 }, "Progress to the weekly goal"));
    let rest = match s.rest {
        0 => "no rest weeks saved".to_string(),
        1 => "1 rest week saved".into(),
        n => format!("{n} rest weeks saved"),
    };
    t.append(&text(&format!("Streak: {} {}, {rest}", s.weeks, if s.weeks == 1 { "week" } else { "weeks" }), "dim-label"));
    let go = button("Log study time", "", w, dialogs::study);
    go.set_halign(gtk::Align::Start);
    t.append(&go);
    f.append(&t);
    // The next date
    let t = tile(false);
    t.append(&text("NEXT DATE", "section"));
    match g.dates().first() {
        Some((day, _, title)) => {
            t.append(&text(title, "big"));
            t.append(&text(&format!("{}, {}", days::us(*day), days::away(*day, now)), if *day < now { "warm" } else { "dim-label" }));
        }
        None => {
            t.append(&text("Nothing planned", "big"));
            t.append(&text("A step with a date gets done.", "dim-label"));
        }
    }
    let go = button("Dates", "", w, |w| w.go("dates"));
    go.set_halign(gtk::Align::Start);
    go.set_valign(gtk::Align::End);
    go.set_vexpand(true);
    t.append(&go);
    f.append(&t);
    // Otherwise the buttons' push to the bottom stretches the tiles.
    f.set_vexpand(false);
    b.append(&f);
}

fn step_row(w: &Rc<Window>, g: &Game, s: &Step) -> adw::ActionRow {
    let sub = match (g.save.done.get(&s.id), g.save.due.get(&s.id)) {
        (Some(d), _) => format!("Done {}", days::us(*d)),
        (_, Some(d)) => format!("Due {}, {}", days::us(d.day), days::away(d.day, today())),
        _ if s.drills.is_empty() => String::new(),
        _ => format!("{} of {} drills passed", s.drills.iter().filter(|d| g.passes(d) > 0).count(), s.drills.len()),
    };
    let r = row(&s.title, &sub);
    r.add_prefix(&mark(g.done(&s.id)));
    let x = text(&format!("+{}", s.xp), if g.done(&s.id) { "dim-label" } else { "xp" });
    x.set_wrap(false);
    r.add_suffix(&x);
    r.add_suffix(&gtk::Image::from_icon_name("go-next-symbolic"));
    r.set_activatable(true);
    let (w, id) = (Rc::downgrade(w), s.id.clone());
    r.connect_activated(move |_| {
        if let Some(w) = w.upgrade() {
            dialogs::step(&w, &id);
        }
    });
    r
}

pub fn trail(w: &Rc<Window>, b: &gtk::Box) {
    let g = w.game.borrow();
    let current = g.next().map(|s| s.id.clone());
    for (route, head, about) in [
        (Route::Main, "The main route", "From a first terminal to Red Hat Certified Architect in Enterprise Linux."),
        (Route::Side, "Side routes", "Red Hat's other four specializations. Each has its own RHCE and RHCA, except AI for now."),
        (Route::Bonus, "Bonus", ""),
    ] {
        let p = group(head, about);
        for c in g.trail.camps.iter().filter(|c| c.route == route) {
            let (n, of) = g.camp(&c.id);
            let e = adw::ExpanderRow::builder().use_markup(false).title(&c.name).subtitle(&c.about).build();
            e.set_subtitle_lines(0);
            let t = text(&format!("{n} / {of}"), if n == of { "xp" } else { "dim-label" });
            t.set_wrap(false);
            e.add_suffix(&t);
            c.steps.iter().for_each(|s| e.add_row(&step_row(w, &g, s)));
            e.set_expanded(c.steps.iter().any(|s| Some(&s.id) == current.as_ref()));
            p.add(&e);
        }
        b.append(&p);
    }
    let p = group("Titles", "Red Hat awards these by itself once you hold the exams, and so does Climb.");
    for t in &g.trail.titles {
        let n = t.all.iter().filter(|e| g.done(e)).count() + t.any.iter().filter(|e| g.done(e)).count().min(t.count);
        let all: Vec<String> = t.all.iter().map(|e| e.to_uppercase()).collect();
        let needs =
            if t.count > 0 { format!("{}, and any {} specialist exams of this route", all.join(" and "), t.count) } else { all.join(" and ") };
        let r = row(&t.name, &needs);
        r.add_prefix(&mark(g.done(&t.id)));
        let x = text(&format!("{n} / {}", t.all.len() + t.count), if g.done(&t.id) { "xp" } else { "dim-label" });
        x.set_wrap(false);
        r.add_suffix(&x);
        p.add(&r);
    }
    b.append(&p);
    b.append(&text(&format!("Exam list compared with redhat.com on {}. Check there before you pay for one.", g.trail.checked), "dim-label"));
}

pub fn drills(w: &Rc<Window>, b: &gtk::Box) {
    let g = w.game.borrow();
    let vm = g.save.vm.clone();
    let p = group("Practice VM", "Climb looks at your VM over SSH and only reads. The work is yours.");
    let r = row(
        if vm.is_empty() { "No VM yet" } else { &vm },
        if vm.is_empty() {
            "Drills are checked for real, on a separate machine you can throw away."
        } else {
            "Start from a clean snapshot for the fairest check."
        },
    );
    r.add_suffix(&button(if vm.is_empty() { "Set up" } else { "Change" }, if vm.is_empty() { "suggested-action" } else { "" }, w, dialogs::vm));
    p.add(&r);
    b.append(&p);

    let p = group("Boss fights", "Timed mock exams. No hints, restart the VM before you hand in, and 70% wins.");
    for boss in &g.trail.bosses {
        let r = row(&boss.name, &format!("{} {}.", boss.about, hours(boss.minutes)));
        if g.beaten(&boss.id) {
            r.add_prefix(&mark(true));
        }
        let x = text(&format!("+{}", if g.beaten(&boss.id) { boss.xp / 5 } else { boss.xp }), "xp");
        x.set_wrap(false);
        r.add_suffix(&x);
        let id = boss.id.clone();
        r.add_suffix(&button("Fight", "", w, move |w| fight::ask_boss(w, &id)));
        p.add(&r);
    }
    b.append(&p);

    let p = group("Drills", "New names and numbers every time. A repeat pays a quarter, once a day.");
    for d in &g.drills.drills {
        let n = g.passes(&d.id);
        let mut sub = format!("About {} min", d.minutes);
        if d.disk {
            sub.push_str(", needs an empty disk");
        }
        if d.net {
            sub.push_str(", needs internet in the VM");
        }
        if n > 0 {
            sub.push_str(&format!(". Passed {}", if n == 1 { "once".to_string() } else { format!("{n} times") }));
        }
        let r = row(&d.title, &sub);
        r.add_prefix(&mark(n > 0));
        let x = text(&format!("+{}", if n > 0 { d.xp / 4 } else { d.xp }), if n > 0 { "dim-label" } else { "xp" });
        x.set_wrap(false);
        r.add_suffix(&x);
        let id = d.id.clone();
        r.add_suffix(&button("Start", "", w, move |w| fight::start(w, None, vec![id.clone()])));
        p.add(&r);
    }
    b.append(&p);
}

pub fn rewards(w: &Rc<Window>, b: &gtk::Box) {
    let g = w.game.borrow();
    let best = g.streak(today()).best;
    let p = group("Your rewards", "Promise yourself something real. Climb keeps it locked until you've earned it.");
    p.set_header_suffix(Some(&button("Add", "suggested-action", w, dialogs::reward)));
    if g.save.rewards.is_empty() {
        p.add(&row("Nothing promised yet", "For example: a lens when you pass EX200, a movie night for four good weeks."));
    }
    for (i, r) in g.save.rewards.iter().enumerate() {
        let sub = match (r.taken, r.earned) {
            (Some(d), _) => format!("Enjoyed {}", days::us(d)),
            (_, Some(d)) => format!("Earned {}. Go and get it.", days::us(d)),
            _ => g.goal_text(&r.goal),
        };
        debug_assert!(r.earned.is_some() || !g.goal_met(&r.goal, best));
        let a = row(&r.name, &sub);
        a.add_prefix(&if r.earned.is_some() { mark(true) } else { gtk::Image::from_icon_name("changes-prevent-symbolic") });
        if r.earned.is_some() && r.taken.is_none() {
            a.add_suffix(&button("Got it", "suggested-action", w, move |w| {
                w.change(|g, d| {
                    if let Some(r) = g.save.rewards.get_mut(i) {
                        r.taken = Some(d);
                    }
                    vec![]
                })
            }));
        }
        let name = r.name.clone();
        let x = button("", "flat", w, move |w| dialogs::drop_reward(w, i, &name));
        x.set_icon_name("user-trash-symbolic");
        x.set_tooltip_text(Some("Remove this reward"));
        a.add_suffix(&x);
        p.add(&a);
    }
    b.append(&p);

    b.append(&text(&format!("Badges, {} of {}", g.save.badges.len(), BADGES.len()), "title-4"));
    let f = grid(4);
    for x in &BADGES {
        let have = g.save.badges.get(x.id);
        let t = tile(have.is_some());
        if have.is_none() {
            t.add_css_class("off");
        }
        t.append(&text(x.name, if have.is_some() { "big good" } else { "big" }));
        t.append(&text(x.how, "dim-label"));
        put(&f, &t);
    }
    b.append(&f);
}

pub fn dates(w: &Rc<Window>, b: &gtk::Box) {
    let g = w.game.borrow();
    let now = today();
    let p = group("Coming up", "Set a day on any step. Phosphor Date can remind you; it asks before it saves.");
    let all = g.dates();
    if all.is_empty() {
        let r = row("No dates yet", "Open a step on the Trail and choose a day.");
        r.add_suffix(&button("Trail", "", w, |w| w.go("trail")));
        p.add(&r);
    }
    for (day, id, title) in all {
        let r = row(&title, &format!("{}, {}", days::us(day), days::away(day, now)));
        if day < now {
            r.add_css_class("warm");
        }
        let exam = g.trail.step(&id).is_some_and(|s| s.kind == Kind::Exam);
        r.add_prefix(&gtk::Image::from_icon_name(if exam { "starred-symbolic" } else { "x-office-calendar-symbolic" }));
        if g.save.due.get(&id).is_some_and(|d| d.in_date) {
            let t = text("In Date", "good");
            t.set_wrap(false);
            r.add_suffix(&t);
        } else {
            let i = id.clone();
            r.add_suffix(&button("Add to Date", "", w, move |w| w.to_date(&i)));
        }
        let i = id.clone();
        r.add_suffix(&button("Open", "flat", w, move |w| dialogs::step(w, &i)));
        p.add(&r);
    }
    b.append(&p);
    let r = g.renewals();
    if !r.is_empty() {
        let p = group("Renew by", "Red Hat certifications are good for three years. An expired one has to be earned again.");
        r.iter().for_each(|(d, t)| p.add(&row(t, &format!("{}, {}", days::us(*d), days::away(*d, now)))));
        b.append(&p);
    }
}
