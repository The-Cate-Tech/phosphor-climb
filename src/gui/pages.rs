// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Dennis Walter Godowsky
//! The five pages. Rebuilt whole after every change; there isn't much of them.
use super::window::{text, today, Window};
use super::{dialogs, fight, flashui, fx, mountain};
use adw::prelude::*;
use phosphor_climb::days;
use phosphor_climb::game::{hours, Game, BADGES, QUEST_XP, RANKS};
use phosphor_climb::trail::{Kind, Route, Step};
use std::cell::Cell;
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

    let area = gtk::DrawingArea::builder().content_height(196).hexpand(true).build();
    area.set_accessible_role(gtk::AccessibleRole::Img);
    let (d, of) = (
        g.trail.camps.iter().filter(|c| c.route == Route::Main).map(|c| g.camp(&c.id).0).sum::<usize>(),
        g.trail.camps.iter().filter(|c| c.route == Route::Main).map(|c| g.camp(&c.id).1).sum::<usize>(),
    );
    area.update_property(&[gtk::accessible::Property::Label(&format!("The route to the summit. {d} of {of} steps done."))]);
    let pulse = Rc::new(Cell::new(0.0));
    let (ww, p2) = (Rc::downgrade(w), pulse.clone());
    area.set_draw_func(move |a, c, x, y| {
        if let Some(w) = ww.upgrade() {
            mountain::draw(a, c, x, y, &w.game.borrow(), w.shown_at.get(), p2.get());
        }
    });
    if fx::motion() {
        // The climber walks to where you are now, and breathes while waiting.
        let (ww, last) = (Rc::downgrade(w), Cell::new(0i64));
        area.add_tick_callback(move |a, clock| {
            let Some(w) = ww.upgrade() else { return gtk::glib::ControlFlow::Break };
            let t = clock.frame_time();
            if !a.is_mapped() || t - last.get() < 33_000 {
                return gtk::glib::ControlFlow::Continue;
            }
            last.set(t);
            let Ok(g) = w.game.try_borrow() else { return gtk::glib::ControlFlow::Continue };
            let (at, to) = (w.shown_at.get(), mountain::progress(&g));
            w.shown_at.set(if (to - at).abs() < 0.003 { to } else { at + (to - at) * 0.09 });
            pulse.set((t % 2_600_000) as f64 / 2_600_000.0);
            a.queue_draw();
            gtk::glib::ControlFlow::Continue
        });
    } else {
        w.shown_at.set(mountain::progress(&g));
    }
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
    let rank_bar = to.map(|_| bar(0.0, "Progress to the next rank"));
    if let (Some(rb), Some(to)) = (&rank_bar, to) {
        b.append(rb);
        b.append(&text(&format!("{} XP to {}", to - xp, RANKS[n].1), "dim-label"));
    }
    // Numbers glide from what the screen showed last.
    let (x2, was) = (x.clone(), w.shown_xp.replace(xp));
    fx::count(&x, f64::from(was), f64::from(xp), move |v| {
        x2.set_label(&format!("{} XP", v.round() as u32));
        if let (Some(rb), Some(to)) = (&rank_bar, to) {
            rb.set_fraction(((v - f64::from(from)) / f64::from(to - from)).clamp(0.0, 1.0));
        }
    });
    let summit = g.summit().1;
    b.append(&text(
        &match (g.summit_left(), g.pace(now)) {
            (0, _) => format!("Summit reached: {summit}. Choose the next one in Settings."),
            (1, None) => format!("Your summit: {summit}. One step to go."),
            (left, None) => format!("Your summit: {summit}. {left} steps to go. Put a date on the exam and Climb works out your pace."),
            (left, Some((day, each))) => {
                format!(
                    "Your summit: {summit}, on {}. {left} steps to go: one every {} keeps you on time.",
                    days::us(day),
                    if each == 1 { "day".to_string() } else { format!("{each} days") }
                )
            }
        },
        "",
    ));

    // Today
    let quests = g.quests(now);
    let all = quests.iter().all(|q| q.done);
    let t = tile(false);
    if !all {
        t.add_css_class("ready");
    }
    t.append(&text("TODAY", "section"));
    for q in &quests {
        let line = gtk::Box::new(gtk::Orientation::Horizontal, 10);
        line.append(&mark(q.done));
        let l = text(q.text, if q.done { "quest-done" } else { "" });
        l.set_hexpand(true);
        line.append(&l);
        let p = text(&format!("+{QUEST_XP}"), if q.done { "dim-label" } else { "xp" });
        p.set_wrap(false);
        line.append(&p);
        t.append(&line);
    }
    let low = gtk::Box::new(gtk::Orientation::Horizontal, 10);
    let cache = text(
        &match g.cache_found(now) {
            Some(xp) => format!("Summit cache opened: +{xp} XP. A new one waits tomorrow."),
            None => "Finish all three to open today's summit cache. What's inside changes every day.".to_string(),
        },
        "dim-label",
    );
    cache.set_hexpand(true);
    low.append(&cache);
    let play = button("Flash round", "suggested-action pill", w, flashui::open);
    play.set_tooltip_text(Some("A minute of quick questions (Ctrl+F)"));
    low.append(&play);
    t.append(&low);
    b.append(&t);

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
            let go = button("Open", "", w, move |w| dialogs::step(w, &id));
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
    let dots = gtk::Box::new(gtk::Orientation::Horizontal, 5);
    let mut met = 0;
    for wk in week - 7..=week {
        let dot = gtk::Box::new(gtk::Orientation::Horizontal, 0);
        dot.add_css_class("week");
        dot.set_valign(gtk::Align::Center);
        if g.save.off.contains(&wk) {
            dot.add_css_class("rest");
        } else if g.week_minutes(wk) >= g.goal(wk) {
            dot.add_css_class("met");
            met += 1;
        } else if wk == week {
            dot.add_css_class("now");
        }
        dots.append(&dot);
    }
    dots.set_accessible_role(gtk::AccessibleRole::Img);
    dots.update_property(&[gtk::accessible::Property::Label(&format!("Goal reached in {met} of the last 8 weeks"))]);
    dots.set_tooltip_text(Some("Your last 8 weeks"));
    t.append(&dots);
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
    let p = group("Your own steps", "Anything else that moves you forward. You decide what it's worth.");
    p.set_header_suffix(Some(&button("Add", "", w, dialogs::own)));
    if g.save.own.is_empty() {
        p.add(&row("Nothing of your own yet", "For example: finish a chapter, fix something on your home server, teach someone a command."));
    }
    for o in &g.save.own {
        let r = row(&o.title, &o.done.map_or(String::new(), |d| format!("Done {}", days::us(d))));
        r.add_prefix(&mark(o.done.is_some()));
        let x = text(&format!("+{}", o.xp), if o.done.is_some() { "dim-label" } else { "xp" });
        x.set_wrap(false);
        r.add_suffix(&x);
        let id = o.id;
        if o.done.is_none() {
            r.add_suffix(&button("Done", "suggested-action", w, move |w| w.change(|g, t| g.own_done(id, t))));
        }
        let x = button("", "flat", w, move |w| {
            w.change(|g, _| {
                g.own_drop(id);
                vec![]
            })
        });
        x.set_icon_name("user-trash-symbolic");
        x.set_tooltip_text(Some("Remove this step, and its XP"));
        r.add_suffix(&x);
        p.add(&r);
    }
    b.append(&p);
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

    let p = group("Flash rounds", "A minute of quick questions on commands. No VM needed, and good for a spare moment.");
    let best = g.save.flash_best;
    let r = row(
        "Flash round",
        &format!(
            "{} questions. Ones you miss come back sooner.{}",
            w.bank.cards.len(),
            if best > 0 { format!(" Record: {best} points.") } else { String::new() }
        ),
    );
    r.add_suffix(&button("Play", "suggested-action", w, flashui::open));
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
