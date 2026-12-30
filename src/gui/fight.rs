// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Dennis Walter Godowsky
//! The page for a drill or a boss fight: the tasks, the clock, and the check.
use super::window::{now, scroller, text, Window};
use super::{dialogs, work};
use adw::prelude::*;
use gtk::glib;
use phosphor_climb::drills::{look, Drill, Drills, Report};
use phosphor_climb::game::{hours, Active};
use std::rc::Rc;

pub struct Fight {
    page: adw::NavigationPage,
    clock: gtk::Label,
    check: gtk::Button,
    up: gtk::Button,
    status: gtk::Label,
    /// The lines of each drill's result
    marks: Vec<gtk::Box>,
    drills: Vec<Drill>,
}

fn dealt(w: &Window, ids: &[String], seed: u64) -> Vec<Drill> {
    let g = w.game.borrow();
    ids.iter().filter_map(|i| g.drills.deal(i, seed)).collect()
}

pub fn ask_boss(w: &Rc<Window>, id: &str) {
    let Some(b) = w.game.borrow().trail.boss(id).cloned() else { return };
    let d = adw::AlertDialog::new(
        Some(&b.name),
        Some(&format!(
            "{} drills, {}, no hints. The clock starts when the VM answers and doesn't stop.\n\nRoll the VM back to its clean snapshot first. At the end, restart it: like in the exam, only what survives a restart counts.",
            b.count,
            hours(b.minutes)
        )),
    );
    d.add_responses(&[("no", "Not yet"), ("yes", "Fight")]);
    d.set_response_appearance("yes", adw::ResponseAppearance::Suggested);
    d.set_close_response("no");
    let w2 = w.clone();
    d.connect_response(Some("yes"), move |_, _| start(&w2, Some(b.id.clone()), vec![]));
    d.present(Some(&w.win));
}

/// Looks at the VM first: it has to answer, and the work must not be there already.
pub fn start(w: &Rc<Window>, boss: Option<String>, ids: Vec<String>) {
    if w.busy.get() {
        w.say("Still looking at the VM");
        return;
    }
    if w.game.borrow().save.active.is_some() {
        w.say("Finish or give up this one first");
        show(w);
        return;
    }
    let vm = w.game.borrow().save.vm.clone();
    if vm.is_empty() {
        dialogs::vm(w);
        return;
    }
    let seed = {
        let g = w.game.borrow();
        (now() as u64).wrapping_mul(1009).wrapping_add(g.save.deals)
    };
    let ids = match &boss {
        Some(b) => w.game.borrow().boss_drills(b, seed),
        None => ids,
    };
    w.busy.set(true);
    w.say("Looking at the VM\u{2026}");
    let w = w.clone();
    let ask = ids.clone();
    work(
        move || {
            // Old work can match new names by chance, so deal again before complaining.
            let all = Drills::load();
            let mut last = Err(String::new());
            for seed in seed..seed + 4 {
                let drills: Vec<Drill> = ask.iter().filter_map(|i| all.deal(i, seed)).collect();
                let r = look(&vm, &drills)?;
                let old = (0..drills.len()).any(|n| r.drill_passed(n));
                last = Ok((seed, drills, r));
                if !old {
                    break;
                }
            }
            last
        },
        move |r| {
            w.busy.set(false);
            let (seed, drills, r) = match r {
                Some(Ok(r)) => r,
                Some(Err(e)) => return w.tell("The VM", &e),
                None => return w.say("Something went wrong inside Climb. Please try again."),
            };
            let disks = drills.iter().filter(|d| d.disk).count();
            if disks > 0 && r.spare_disks == 0 {
                return w.tell("The VM needs an empty disk", "Add one of 5 GB, or roll back to the snapshot where it was still empty.");
            }
            if let Some(n) = (0..drills.len()).find(|n| r.drill_passed(*n)) {
                return w.tell(
                    "That's already done on this VM",
                    &format!(
                        "\u{201c}{}\u{201d} would pass before you start. Roll the VM back to its clean snapshot, then try again.",
                        drills[n].title
                    ),
                );
            }
            w.change(|g, _| {
                g.save.deals += 1;
                g.save.active = Some(Active { boss, drills: ids, seed, started: now(), boot: r.boot.clone(), machine: r.machine.clone() });
                vec![]
            });
            resume(&w);
        },
    );
}

fn show(w: &Rc<Window>) {
    let have = w.fight.borrow().clone();
    match have {
        Some(f) if w.nav.visible_page().as_ref() != Some(&f.page) => {
            w.nav.pop_to_tag("main");
            w.nav.push(&f.page);
        }
        Some(_) => {}
        None => resume(w),
    }
}

fn left(w: &Window) -> Option<i64> {
    let g = w.game.borrow();
    let a = g.save.active.as_ref()?;
    let b = g.trail.boss(a.boss.as_ref()?)?;
    Some(a.started + b.minutes * 60 - now())
}

/// Opens the page for what's going on, also after Climb was closed in the middle.
pub fn resume(w: &Rc<Window>) {
    let Some(a) = w.game.borrow().save.active.clone() else { return };
    let drills = dealt(w, &a.drills, a.seed);
    let boss = a.boss.as_ref().and_then(|b| w.game.borrow().trail.boss(b).cloned());
    let title = boss.as_ref().map_or_else(|| drills.first().map_or(String::new(), |d| d.title.clone()), |b| b.name.clone());

    let inside = gtk::Box::new(gtk::Orientation::Vertical, 14);
    let mut marks = vec![];
    for (n, d) in drills.iter().enumerate() {
        let t = gtk::Box::new(gtk::Orientation::Vertical, 10);
        t.add_css_class("tile");
        t.append(&text(&if boss.is_some() { format!("{}. {}", n + 1, d.title) } else { d.title.clone() }, "title-4"));
        for l in &d.task {
            let l = text(l, "");
            l.set_selectable(true);
            l.set_focusable(false);
            t.append(&l);
        }
        if boss.is_none() {
            let e = gtk::Expander::builder().label("Hint").child(&text(&d.hint, "dim-label")).build();
            t.append(&e);
        }
        let m = gtk::Box::new(gtk::Orientation::Vertical, 6);
        t.append(&m);
        marks.push(m);
        inside.append(&t);
    }
    let status = text(
        if boss.is_some() {
            "Done? Restart the VM, wait until it's up, then hand in. Leave time for that."
        } else {
            "Do it on the VM, then let Climb look."
        },
        "dim-label",
    );
    inside.append(&status);
    let foot = gtk::Box::builder().spacing(10).halign(gtk::Align::Center).build();
    let up = gtk::Button::with_label("Give up");
    let check = gtk::Button::with_label(if boss.is_some() { "Hand in" } else { "Check my work" });
    check.add_css_class("suggested-action");
    foot.append(&up);
    foot.append(&check);
    inside.append(&foot);

    let head = adw::HeaderBar::new();
    let clock = text("", "xp");
    clock.set_wrap(false);
    head.pack_end(&clock);
    let v = adw::ToolbarView::new();
    v.add_top_bar(&head);
    v.set_content(Some(&scroller(&inside)));
    let page = adw::NavigationPage::builder().title(&title).child(&v).build();
    let f = Rc::new(Fight { page, clock, check, up: up.clone(), status, marks, drills });
    *w.fight.borrow_mut() = Some(f.clone());
    let w2 = Rc::downgrade(w);
    f.check.connect_clicked(move |_| {
        if let Some(w) = w2.upgrade() {
            hand_in(&w);
        }
    });
    let w2 = Rc::downgrade(w);
    up.connect_clicked(move |_| {
        if let Some(w) = w2.upgrade() {
            give_up(&w);
        }
    });
    let (w2, f2) = (Rc::downgrade(w), Rc::downgrade(&f));
    glib::timeout_add_seconds_local(1, move || {
        let (Some(w), Some(f)) = (w2.upgrade(), f2.upgrade()) else { return glib::ControlFlow::Break };
        tick(&w, &f)
    });
    tick(w, &f);
    show(w);
}

fn tick(w: &Rc<Window>, f: &Rc<Fight>) -> glib::ControlFlow {
    let Some(started) = w.game.borrow().save.active.as_ref().map(|a| a.started) else { return glib::ControlFlow::Break };
    match left(w) {
        Some(s) if s > 0 => {
            f.clock.set_label(&format!("{}:{:02}:{:02} left", s / 3600, s / 60 % 60, s % 60));
            if s < 600 {
                f.clock.remove_css_class("xp");
                f.clock.add_css_class("warm");
            }
        }
        Some(_) => {
            f.clock.set_label("Time's up");
            // A check that began in time may still finish.
            if !w.busy.get() && w.win.visible_dialog().is_none() {
                f.check.set_visible(false);
                f.up.set_label("Back");
                f.status.set_label("Time ran out before you handed in.");
                over(w, 0, f.drills.len());
                return glib::ControlFlow::Break;
            }
        }
        None => {
            let s = (now() - started).max(0);
            f.clock.set_label(&format!("{}:{:02}", s / 60, s % 60));
        }
    }
    glib::ControlFlow::Continue
}

fn over(w: &Rc<Window>, right: usize, of: usize) {
    let started = w.game.borrow().save.active.as_ref().map_or(now(), |a| a.started);
    let mins = (now() - started) / 60;
    w.change(|g, t| g.boss_done(right, of, mins, t));
}

fn give_up(w: &Rc<Window>) {
    if w.busy.get() {
        return w.say("Still looking at the VM");
    }
    if w.game.borrow().save.active.is_none() {
        w.nav.pop_to_tag("main");
        return;
    }
    let d = adw::AlertDialog::new(Some("Give up this one?"), Some("It costs nothing. The next try brings new names and numbers."));
    d.add_responses(&[("no", "Keep going"), ("yes", "Give up")]);
    d.set_close_response("no");
    let w2 = w.clone();
    d.connect_response(Some("yes"), move |_, _| {
        w2.fight.borrow_mut().take();
        w2.nav.pop_to_tag("main");
        w2.change(|g, _| {
            g.save.active = None;
            vec![]
        });
    });
    d.present(Some(&w.win));
}

fn paint(f: &Fight, r: &Report) {
    for (n, (d, m)) in f.drills.iter().zip(&f.marks).enumerate() {
        super::window::clear(m);
        for (j, (say, _)) in d.checks.iter().enumerate() {
            let ok = r.passed[n][j];
            let line = gtk::Box::new(gtk::Orientation::Horizontal, 8);
            let i = gtk::Image::from_icon_name(if ok { "object-select-symbolic" } else { "window-close-symbolic" });
            i.add_css_class(if ok { "good" } else { "bad" });
            i.update_property(&[gtk::accessible::Property::Label(if ok { "Passed" } else { "Not yet" })]);
            line.append(&i);
            line.append(&text(say, ""));
            m.append(&line);
        }
    }
}

fn hand_in(w: &Rc<Window>) {
    let Some(f) = w.fight.borrow().clone() else { return };
    let Some(a) = w.game.borrow().save.active.clone() else { return };
    if w.busy.replace(true) {
        return w.say("Still looking at the VM");
    }
    f.check.set_sensitive(false);
    f.status.set_label("Looking at the VM\u{2026}");
    let (vm, ask) = (w.game.borrow().save.vm.clone(), f.drills.clone());
    let w = w.clone();
    work(
        move || look(&vm, &ask),
        move |r| {
            w.busy.set(false);
            f.check.set_sensitive(true);
            let r = match r {
                Some(Ok(r)) => r,
                Some(Err(e)) => {
                    f.status.set_label("The VM couldn't be checked. Nothing was handed in.");
                    return w.tell("The VM", &e);
                }
                None => return f.status.set_label("Something went wrong inside Climb. Please try again."),
            };
            if r.machine != a.machine {
                f.status.set_label("That's a different VM from the one you started on. Nothing was handed in.");
                return;
            }
            if a.boss.is_some() && r.boot == a.boot {
                f.status
                    .set_label("Restart the VM first. Only what survives a restart counts. Nothing was handed in, and the clock is still running.");
                return;
            }
            paint(&f, &r);
            let right = (0..f.drills.len()).filter(|n| r.drill_passed(*n)).count();
            if a.boss.is_some() {
                f.status.set_label(&format!("{right} of {} drills passed.", f.drills.len()));
                f.check.set_visible(false);
                f.up.set_label("Back");
                over(&w, right, f.drills.len());
            } else if right == 1 {
                f.status.set_label("All of it is right.");
                f.check.set_visible(false);
                f.up.set_label("Back");
                let mins = (now() - a.started) / 60;
                w.change(|g, t| g.drill_passed(&a.drills[0], mins, t));
            } else {
                f.status.set_label("Not yet. Fix what's marked and check again; there's no penalty.");
            }
        },
    );
}
