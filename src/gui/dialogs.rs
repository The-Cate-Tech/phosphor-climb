// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Dennis Walter Godowsky
use super::window::{text, today, Window};
use super::{chat, fight, theme, work};
use adw::prelude::*;
use gtk::glib;
use phosphor_climb::days::{self, Day};
use phosphor_climb::game::SUMMITS;
use phosphor_climb::game::{hours, Due, Goal, Reward, What};
use phosphor_climb::trail::Kind;
use phosphor_climb::update::{self, Update};
use phosphor_climb::{drills, APP_ID, BYLINE, STAGE, VERSION};
use std::cell::Cell;
use std::rc::Rc;

fn dialog(title: &str, inside: &impl IsA<gtk::Widget>, width: i32) -> adw::Dialog {
    let v = adw::ToolbarView::new();
    v.add_top_bar(&adw::HeaderBar::new());
    let s = gtk::ScrolledWindow::builder().child(inside).hscrollbar_policy(gtk::PolicyType::Never).propagate_natural_height(true).build();
    v.set_content(Some(&s));
    adw::Dialog::builder().title(title).content_width(width).child(&v).build()
}

fn column() -> gtk::Box {
    let b = gtk::Box::new(gtk::Orientation::Vertical, 14);
    b.set_margin_top(6);
    b.set_margin_bottom(20);
    b.set_margin_start(20);
    b.set_margin_end(20);
    b
}

fn button(label: &str, class: &str) -> gtk::Button {
    let b = gtk::Button::with_label(label);
    class.split(' ').filter(|c| !c.is_empty()).for_each(|c| b.add_css_class(c));
    b
}

fn day_of(c: &gtk::Calendar) -> Day {
    let d = c.date();
    days::from_ymd(d.year().into(), d.month().into(), d.day_of_month().into())
}

fn show_day(c: &gtk::Calendar, day: Day) {
    let (y, m, d) = days::to_ymd(day);
    if let Ok(t) = glib::DateTime::from_local(y as i32, m as i32, d as i32, 12, 0, 0.0) {
        c.select_day(&t);
    }
}

pub fn step(w: &Rc<Window>, id: &str) {
    let (s, done, due) = {
        let g = w.game.borrow();
        let Some(s) = g.trail.step(id).cloned() else { return };
        (s, g.save.done.get(id).copied(), g.save.due.get(id).copied())
    };
    let b = column();
    b.append(&text(&s.title, "title-3"));
    b.append(&text(&s.why, ""));
    let d = dialog(
        match s.kind {
            Kind::Exam => "Exam",
            Kind::Skill => "Skill",
            _ => "Step",
        },
        &b,
        460,
    );
    if let Some(u) = s.url.clone() {
        let l = button("Open the web page", "");
        l.set_halign(gtk::Align::Start);
        l.set_tooltip_text(Some(&u));
        let w = w.clone();
        l.connect_clicked(move |_| w.open_link(&u));
        b.append(&l);
    }
    if !s.drills.is_empty() {
        let p = adw::PreferencesGroup::builder().title("Drills for this").build();
        for x in &s.drills {
            let g = w.game.borrow();
            let Some(q) = g.drills.get(x) else { continue };
            let r = adw::ActionRow::builder().use_markup(false).title(&q.title).activatable(true).build();
            if g.passes(x) > 0 {
                let i = gtk::Image::from_icon_name("object-select-symbolic");
                i.add_css_class("good");
                r.add_suffix(&i);
            }
            r.add_suffix(&gtk::Image::from_icon_name("go-next-symbolic"));
            let (w, x, d) = (w.clone(), x.clone(), d.clone());
            r.connect_activated(move |_| {
                d.force_close();
                fight::start(&w, None, vec![x.clone()]);
            });
            p.add(&r);
        }
        b.append(&p);
    }
    if let Some(day) = done {
        b.append(&text(&format!("Done {}, +{} XP", days::us(day), s.xp), "good big"));
        let u = button("Not done after all", "");
        let (w2, d2, id) = (w.clone(), d.clone(), s.id.clone());
        u.connect_clicked(move |_| {
            d2.force_close();
            w2.change(|g, _| {
                g.undo(&id);
                vec![]
            });
            w2.say("Taken back, with its XP");
        });
        b.append(&u);
        d.present(Some(&w.win));
        return;
    }
    if s.kind == Kind::Skill {
        b.append(&text("Tick it when you can do all of this without notes and without an AI.", "dim-label"));
    }

    // One calendar: when it's due, or for an exam also the day it was.
    let set = adw::ExpanderRow::builder().title(if s.kind == Kind::Exam { "Exam day" } else { "Due date" }).build();
    let cal = gtk::Calendar::new();
    cal.set_margin_top(8);
    cal.set_margin_bottom(8);
    cal.set_margin_start(8);
    cal.set_margin_end(8);
    show_day(&cal, due.map_or(today(), |d| d.day));
    set.set_subtitle(&due.map_or("Not set".to_string(), |x| format!("{}, {}", days::us(x.day), days::away(x.day, today()))));
    set.add_row(&cal);
    let d2 = d.clone();
    set.connect_expanded_notify(move |e| d2.set_content_height(if e.is_expanded() { 720 } else { -1 }));
    let keep = gtk::Box::builder().spacing(8).margin_top(4).margin_bottom(12).margin_start(12).margin_end(12).halign(gtk::Align::End).build();
    if due.is_some() {
        let x = button("Remove", "flat");
        let (w, d, id) = (w.clone(), d.clone(), s.id.clone());
        let in_date = due.is_some_and(|d| d.in_date);
        x.connect_clicked(move |_| {
            d.force_close();
            w.change(|g, _| {
                g.save.due.remove(&id);
                vec![]
            });
            w.say(if in_date { "Removed here. Phosphor Date still has it" } else { "Date removed" });
        });
        keep.append(&x);
    }
    for (label, class, send) in [("Save", "", false), ("Save and add to Phosphor Date", "suggested-action", true)] {
        let x = button(label, class);
        let (w, d, id, cal) = (w.clone(), d.clone(), s.id.clone(), cal.clone());
        x.connect_clicked(move |_| {
            let day = day_of(&cal);
            if day < today() {
                w.tell("That day is over", "Pick today or a later day.");
                return;
            }
            d.force_close();
            let was = w.game.borrow().save.due.get(&id).copied();
            let moved = was.is_some_and(|x| x.in_date && x.day != day);
            w.change(|g, _| {
                g.save.due.insert(id.clone(), Due { day, in_date: was.is_some_and(|x| x.in_date && x.day == day) });
                vec![]
            });
            if moved {
                w.tell(
                    "Phosphor Date still has the old day",
                    "Climb can't change what's in your calendar. Move the event in Phosphor Date, or delete it there and add this one.",
                );
            } else if send {
                w.to_date(&id);
            }
        });
        keep.append(&x);
    }
    set.add_row(&keep);
    let p = adw::PreferencesGroup::new();
    p.add(&set);
    b.append(&p);

    if s.kind == Kind::Exam {
        b.append(&text("After the exam, choose the day it was above. A day still to come counts as today.", "dim-label"));
        let r = gtk::Box::builder().spacing(10).homogeneous(true).build();
        for (label, class, passed) in [("Not this time", "", false), ("I passed!", "suggested-action", true)] {
            let x = button(label, class);
            let (w, d, id, cal) = (w.clone(), d.clone(), s.id.clone(), cal.clone());
            x.connect_clicked(move |_| {
                let day = day_of(&cal);
                d.force_close();
                w.change(|g, t| if passed { g.finish(&id, day, t) } else { g.tried(&id, day, t) });
            });
            r.append(&x);
        }
        b.append(&r);
    } else {
        let x = button(&format!("Done, +{} XP", s.xp), "suggested-action pill");
        x.set_halign(gtk::Align::Center);
        let (w, d, id) = (w.clone(), d.clone(), s.id.clone());
        x.connect_clicked(move |_| {
            d.force_close();
            w.change(|g, t| g.finish(&id, t, t));
        });
        b.append(&x);
    }
    d.present(Some(&w.win));
}

pub fn study(w: &Rc<Window>) {
    let b = column();
    let d = dialog("Log study time", &b, 420);
    let p = adw::PreferencesGroup::new();
    let m = adw::SpinRow::with_range(5.0, 720.0, 5.0);
    m.set_title("Minutes");
    m.set_value(30.0);
    let what = adw::EntryRow::builder().title("What on? (optional)").build();
    p.add(&m);
    p.add(&what);
    b.append(&p);
    b.append(&text("1 XP a minute, up to 3 hours a day. Drills and boss fights log their own time.", "dim-label"));
    let x = button("Log it", "suggested-action pill");
    x.set_halign(gtk::Align::Center);
    let go = {
        let (w, d, m, what) = (w.clone(), d.clone(), m.clone(), what.clone());
        move || {
            m.update();
            d.force_close();
            w.change(|g, t| g.study(m.value() as i64, &what.text(), t));
        }
    };
    let g = go.clone();
    what.connect_entry_activated(move |_| g());
    x.connect_clicked(move |_| go());
    b.append(&x);
    d.present(Some(&w.win));
}

pub fn log(w: &Rc<Window>) {
    let b = column();
    let g = w.game.borrow();
    b.append(&text(&format!("{} XP, {} logged", g.xp(), hours(g.minutes())), "title-3"));
    let p = adw::PreferencesGroup::new();
    for e in g.save.log.iter().rev().take(200) {
        let time = if e.mins > 0 { format!(", {}", hours(e.mins)) } else { String::new() };
        let r = adw::ActionRow::builder().use_markup(false).title(&e.text).subtitle(format!("{}{time}", days::us(e.day))).build();
        let x = text(&format!("+{}", e.xp), "xp");
        x.set_wrap(false);
        r.add_suffix(&x);
        p.add(&r);
    }
    if g.save.log.is_empty() {
        b.append(&text("Nothing yet.", "dim-label"));
    }
    b.append(&p);
    if g.save.log.last().is_some_and(|e| e.what == What::Study) {
        let x = button("Take back the last entry", "");
        let d = dialog("Your log", &b, 520);
        let (w2, d2) = (w.clone(), d.clone());
        x.connect_clicked(move |_| {
            d2.force_close();
            w2.change(|g, _| {
                g.save.log.pop();
                vec![]
            });
            w2.say("Taken back");
        });
        b.append(&x);
        d.present(Some(&w.win));
    } else {
        dialog("Your log", &b, 520).present(Some(&w.win));
    }
}

pub fn reward(w: &Rc<Window>) {
    let b = column();
    let d = dialog("Promise yourself something", &b, 460);
    let p = adw::PreferencesGroup::new();
    let name = adw::EntryRow::builder().title("The reward").build();
    let mut goals: Vec<Goal> = vec![];
    {
        let g = w.game.borrow();
        goals.extend(
            g.trail.steps().filter(|s| s.kind == Kind::Exam && s.level.is_some() && !g.done(&s.id)).take(3).map(|s| Goal::Step(s.id.clone())),
        );
        goals.extend([Goal::Step("lfs101-done".into()), Goal::Step("book-done".into())]);
        goals.extend(g.trail.bosses.iter().map(|b| Goal::Boss(b.id.clone())));
        goals.extend([4, 8, 12, 26].map(Goal::Streak));
        goals.extend(phosphor_climb::game::RANKS[2..].iter().map(|r| Goal::Xp(r.0)));
        goals.extend(g.trail.titles.iter().map(|t| Goal::Title(t.id.clone())));
        goals.extend(g.trail.steps().filter(|s| s.kind == Kind::Exam).map(|s| Goal::Step(s.id.clone())));
        let best = g.streak(today()).best;
        let mut seen: Vec<Goal> = vec![];
        goals.retain(|x| {
            let new = !g.goal_met(x, best) && !seen.contains(x);
            seen.push(x.clone());
            new
        });
    }
    let words: Vec<String> = goals.iter().map(|x| w.game.borrow().goal_text(x)).collect();
    let words: Vec<&str> = words.iter().map(String::as_str).collect();
    let when = adw::ComboRow::builder().title("Unlocks when you").model(&gtk::StringList::new(&words)).enable_search(true).build();
    when.set_expression(Some(gtk::PropertyExpression::new(gtk::StringObject::static_type(), gtk::Expression::NONE, "string")));
    p.add(&name);
    p.add(&when);
    b.append(&p);
    let x = button("Lock it in", "suggested-action pill");
    x.set_halign(gtk::Align::Center);
    x.set_sensitive(false);
    let y = x.clone();
    name.connect_changed(move |n| y.set_sensitive(!n.text().trim().is_empty()));
    let (w2, d2) = (w.clone(), d.clone());
    x.connect_clicked(move |_| {
        let Some(goal) = goals.get(when.selected() as usize).cloned() else { return };
        d2.force_close();
        w2.change(|g, _| {
            g.save.rewards.push(Reward { name: name.text().trim().chars().take(120).collect(), goal, earned: None, taken: None });
            vec![]
        });
    });
    b.append(&x);
    d.present(Some(&w.win));
}

pub fn drop_reward(w: &Rc<Window>, n: usize, name: &str) {
    let d = adw::AlertDialog::new(Some("Remove this reward?"), Some(name));
    d.add_responses(&[("no", "Keep"), ("yes", "Remove")]);
    d.set_response_appearance("yes", adw::ResponseAppearance::Destructive);
    d.set_close_response("no");
    let w2 = w.clone();
    d.connect_response(Some("yes"), move |_, _| {
        w2.change(|g, _| {
            if n < g.save.rewards.len() {
                g.save.rewards.remove(n);
            }
            vec![]
        })
    });
    d.present(Some(&w.win));
}

pub fn vm(w: &Rc<Window>) {
    let b = column();
    let d = dialog("Practice VM", &b, 500);
    b.append(&text("Use a VM you can throw away, with Rocky 10. Climb signs in with your SSH key and only looks.", ""));
    let p = adw::PreferencesGroup::new();
    let e = adw::EntryRow::builder().title("Address, for example root@192.168.122.50").text(&w.game.borrow().save.vm).build();
    p.add(&e);
    b.append(&p);
    b.append(&text("First time? Send your key once, in a terminal:", "dim-label"));
    let c = text("ssh-copy-id root@192.168.122.50", "code block command");
    c.set_selectable(true);
    c.set_focusable(false);
    b.append(&c);
    let result = text("", "");
    result.set_visible(false);
    let x = button("Check the connection", "suggested-action pill");
    x.set_halign(gtk::Align::Center);
    b.append(&x);
    b.append(&result);
    let w2 = w.clone();
    x.connect_clicked(move |x| {
        let vm = e.text().trim().to_string();
        x.set_sensitive(false);
        result.set_visible(true);
        result.set_label("Looking\u{2026}");
        let (w, x, r, v) = (w2.clone(), x.clone(), result.clone(), vm.clone());
        work(
            move || drills::look(&v, &[]),
            move |a| {
                x.set_sensitive(true);
                match a {
                    Some(Ok(a)) => {
                        let disk = if a.spare_disks == 0 { "\n\nNo empty disk found. The storage drills need one, 2 GB or more." } else { "" };
                        let right = if a.os.contains(" 10") { "" } else { "\n\nThe exam is on version 10, so some drills may not fit this one." };
                        r.set_label(&format!("Connected: {}{right}{disk}", a.os));
                        w.change(|g, _| {
                            g.save.vm = vm;
                            vec![]
                        });
                    }
                    Some(Err(e)) => r.set_label(&e),
                    None => r.set_label("Something went wrong inside Climb. Please try again."),
                }
            },
        );
    });
    d.present(Some(&w.win));
}

pub fn settings(w: &Rc<Window>) {
    let page = adw::PreferencesPage::new();
    let week = days::week(today());
    let p = adw::PreferencesGroup::builder()
        .title("Your week")
        .description("A missed week uses up a rest week instead of ending the streak. Every fourth good week earns one, up to two.")
        .build();
    let goal = adw::SpinRow::with_range(0.5, 40.0, 0.5);
    goal.set_title("Weekly goal, in hours");
    goal.set_subtitle("Counts from this week on");
    goal.set_digits(1);
    goal.set_value(w.game.borrow().goal(week) as f64 / 60.0);
    let off = adw::SwitchRow::builder()
        .title("Take this week off")
        .subtitle("It won't count for or against your streak")
        .active(w.game.borrow().save.off.contains(&week))
        .build();
    p.add(&goal);
    p.add(&off);
    page.add(&p);
    let h = adw::PreferencesGroup::builder().title("Where you're headed").build();
    let summit = adw::ComboRow::builder()
        .title("Your summit")
        .subtitle("Climb counts the steps and sets your pace to here")
        .model(&gtk::StringList::new(&SUMMITS.map(|s| s.1)))
        .build();
    summit.set_selected(SUMMITS.iter().position(|s| s.0 == w.game.borrow().save.summit).unwrap_or(0) as u32);
    h.add(&summit);
    let coach = adw::ActionRow::builder()
        .title("Coach")
        .subtitle(if w.game.borrow().save.coach.on { "On: a model on this PC" } else { "Off. Chat with a model on this PC about your progress" })
        .build();
    let coach_set = gtk::Button::builder().label("Set up").valign(gtk::Align::Center).build();
    coach.add_suffix(&coach_set);
    h.add(&coach);
    page.add(&h);
    let l = adw::PreferencesGroup::builder().title("Look").build();
    let look = adw::ComboRow::builder().title("Colors").model(&gtk::StringList::new(&theme::LOOKS.map(|l| l.1))).build();
    look.set_selected(theme::LOOKS.iter().position(|l| l.0 == w.game.borrow().save.look).unwrap_or(0) as u32);
    l.add(&look);
    page.add(&l);
    let d = adw::PreferencesDialog::new();
    d.add(&page);
    let w2 = w.clone();
    summit.connect_selected_notify(move |c| {
        let id = SUMMITS[c.selected() as usize % SUMMITS.len()].0;
        w2.change(|g, _| {
            g.save.summit = id.into();
            vec![]
        });
    });
    let (w2, d2) = (w.clone(), d.clone());
    coach_set.connect_clicked(move |_| {
        d2.close();
        chat::setup(&w2);
    });
    let w2 = w.clone();
    look.connect_selected_notify(move |c| {
        let id = theme::LOOKS[c.selected() as usize % theme::LOOKS.len()].0;
        w2.themer.apply(id);
        w2.change(|g, _| {
            g.save.look = id.into();
            vec![]
        });
    });
    // The goal and the week off are settled once, when you're done choosing.
    let w2 = w.clone();
    let once = Cell::new(false);
    d.connect_closed(move |_| {
        if once.replace(true) {
            return;
        }
        let (mins, rest) = ((goal.value() * 60.0).round() as i64, off.is_active());
        let g = w2.game.borrow();
        if g.goal(week) == mins && g.save.off.contains(&week) == rest {
            return;
        }
        drop(g);
        w2.change(|g, t| {
            if g.goal(week) != mins {
                // The weeks before keep the goal they had.
                let was = g.goal(week - 1);
                g.save.goals.entry(i64::MIN).or_insert(was);
                g.save.goals.insert(week, mins);
            }
            if rest {
                g.save.off.insert(week)
            } else {
                g.save.off.remove(&week)
            };
            g.settle(t, 0)
        });
    });
    d.present(Some(&w.win));
}

pub fn welcome(w: &Rc<Window>) {
    let d = adw::AlertDialog::new(
        Some("Welcome to the mountain"),
        Some("Steps on the Trail earn XP. Flash rounds take a minute, drills are checked for real on a practice VM, and three small quests wait every day.\n\nWhere are you headed first? You can change it later in Settings."),
    );
    d.add_responses(&[("rhca-el", "RHCA"), ("rhce-el", "RHCE"), ("ex200", "RHCSA")]);
    d.set_response_appearance("ex200", adw::ResponseAppearance::Suggested);
    d.set_default_response(Some("ex200"));
    d.set_close_response("ex200");
    let w2 = w.clone();
    d.connect_response(None, move |_, id| {
        let id = id.to_string();
        w2.change(|g, _| {
            g.save.summit = id;
            vec![]
        });
        w2.say("Already past some steps? Open them on the Trail and mark them done");
    });
    d.present(Some(&w.win));
}

pub fn keys(w: &Rc<Window>) {
    w.tell(
        "Keyboard shortcuts",
        "Alt+1 to Alt+5  The five pages\nCtrl+F  Flash round (1 to 4 answer)\nCtrl+K  Coach\nCtrl+L  Log study time\nCtrl+H  Your log\nCtrl+,  Settings\nF1  About\nCtrl+Q  Close",
    );
}

pub fn own(w: &Rc<Window>) {
    let b = column();
    let d = dialog("A step of your own", &b, 440);
    let p = adw::PreferencesGroup::new();
    let name = adw::EntryRow::builder().title("What will you do?").build();
    const WORTH: [u32; 5] = [25, 50, 100, 250, 500];
    let worth = adw::ComboRow::builder()
        .title("Worth")
        .model(&gtk::StringList::new(&WORTH.map(|x| format!("{x} XP")).each_ref().map(String::as_str)))
        .build();
    worth.set_selected(2);
    p.add(&name);
    p.add(&worth);
    b.append(&p);
    b.append(&text("An evening's work is about 100 XP. A finished course is 500.", "dim-label"));
    let x = button("Add it", "suggested-action pill");
    x.set_halign(gtk::Align::Center);
    x.set_sensitive(false);
    let y = x.clone();
    name.connect_changed(move |n| y.set_sensitive(!n.text().trim().is_empty()));
    let go = {
        let (w, d, name) = (w.clone(), d.clone(), name.clone());
        move || {
            if name.text().trim().is_empty() {
                return;
            }
            d.force_close();
            w.change(|g, _| {
                g.own_add(&name.text(), WORTH[worth.selected() as usize % WORTH.len()]);
                vec![]
            });
        }
    };
    let g = go.clone();
    name.connect_entry_activated(move |_| g());
    x.connect_clicked(move |_| go());
    b.append(&x);
    d.present(Some(&w.win));
}

pub fn beta(w: &Rc<Window>) {
    let d = adw::AlertDialog::new(
        Some("Why this is a beta"),
        Some("Climb is new, and it was built around one person's route: Linux basics, then RHCSA, then on up Red Hat's ladder.\n\n\u{2022} The drills and flash questions cover RHCSA. Everything above it is ticked off by you for now.\n\u{2022} The questions were written with AI help and haven't all been checked by a certified admin. If one looks wrong, trust the man page and report it.\n\u{2022} The XP, ranks and quests are first guesses. They'll be tuned as people really use them.\n\u{2022} Red Hat changes its exams. The list here has a date on it.\n\u{2022} The coach has had little testing with real models.\n\nYour progress is kept through updates. Where this is going: trails for other certifications and other goals, as packs anyone can write.\n\nBETA.md in the project has the full list."),
    );
    d.add_responses(&[("report", "Report something"), ("ok", "Close")]);
    d.set_default_response(Some("ok"));
    d.set_close_response("ok");
    let w2 = w.clone();
    d.connect_response(Some("report"), move |_, _| w2.open_link("https://github.com/The-Cate-Tech/phosphor-climb/issues"));
    d.present(Some(&w.win));
}

pub fn update(w: &Rc<Window>) {
    w.say("Asking the Phosphor repository\u{2026}");
    let w = w.clone();
    work(update::check, move |r| match r {
        Some(Update::Newest) => w.tell("You have the newest version", &format!("Phosphor Climb {VERSION} {STAGE}")),
        Some(Update::Ready(v)) => {
            let d =
                adw::AlertDialog::new(Some("An update is ready"), Some(&format!("Version {v} is in the Phosphor repository. Software installs it.")));
            d.add_responses(&[("no", "Later"), ("go", "Open Software")]);
            d.set_response_appearance("go", adw::ResponseAppearance::Suggested);
            d.set_close_response("no");
            let w2 = w.clone();
            d.connect_response(Some("go"), move |_, _| {
                if std::process::Command::new("gnome-software").arg("--mode=updates").spawn().is_err() {
                    w2.tell("Software isn't installed", "In a terminal: sudo dnf upgrade phosphor-climb");
                }
            });
            d.present(Some(&w.win));
        }
        Some(Update::NotFromRpm) => w.tell(
            "This copy wasn't installed from the RPM",
            "Updates come through the Phosphor repository. Install phosphor-climb from there and it updates with the rest of the system.",
        ),
        Some(Update::Trouble(e)) => w.tell("Couldn't check", &e),
        None => w.say("Something went wrong inside Climb. Please try again."),
    });
}

pub fn about(w: &Rc<Window>) {
    let d = adw::AboutDialog::builder()
        .application_name("Phosphor Climb")
        .application_icon(APP_ID)
        .version(format!("{VERSION} {STAGE}"))
        .developer_name(BYLINE.trim_start_matches("By "))
        .developers(["Dennis Walter Godowsky", "Written with Claude (Anthropic) as a programming assistant"])
        .copyright("\u{a9} 2026 Dennis Walter Godowsky")
        .license_type(gtk::License::Gpl30)
        .website("https://github.com/The-Cate-Tech/phosphor-climb")
        .issue_url("https://github.com/The-Cate-Tech/phosphor-climb/issues")
        .comments("Certifications as a mountain. A beta: it's growing, and so is what it's for. No account, no telemetry.\n\nNot affiliated with or endorsed by Red Hat. Red Hat, RHCSA, RHCE and RHCA are trademarks of Red Hat, Inc. The drills and questions are original practice material, not exam questions. Other certification names belong to their owners.")
        .build();
    d.present(Some(&w.win));
}
