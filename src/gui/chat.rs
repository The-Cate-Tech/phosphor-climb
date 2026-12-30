// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Dennis Walter Godowsky
//! The coach page: text chat with a model on this PC. Nothing is kept after you leave.
use super::window::{clear, text, today, Window};
use super::work;
use adw::prelude::*;
use gtk::{gio, glib};
use phosphor_climb::coach;
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::mpsc;

const NOTICE: &str = "The coach is a language model that runs on this PC. While it's on, Climb gives it your rank, XP, streak, study time, steps done, next step, dates, weak spots and what you type. All of it stays on this PC: Climb refuses every other address.\n\nModels make mistakes, about Linux too. Check a command in its man page before you trust it. Chats aren't saved.";

struct Chat {
    w: Rc<Window>,
    said: RefCell<Vec<(String, String)>>,
    list: gtk::Box,
    scroll: gtk::ScrolledWindow,
    entry: gtk::Entry,
    send: gtk::Button,
    busy: Cell<bool>,
    stop: RefCell<coach::Stop>,
}

pub fn open(w: &Rc<Window>) {
    if w.win.visible_dialog().is_some() {
        return;
    }
    if !w.game.borrow().save.coach.on {
        return setup(w);
    }
    w.nav.pop_to_tag("main");
    let list = gtk::Box::new(gtk::Orientation::Vertical, 10);
    list.set_margin_top(14);
    list.set_margin_bottom(14);
    list.set_margin_start(16);
    list.set_margin_end(16);
    let hello = text("Ask how you're doing, what to do today, or to be quizzed. Or just talk.", "dim-label");
    list.append(&hello);
    let clamp = adw::Clamp::builder().maximum_size(760).child(&list).build();
    let scroll = gtk::ScrolledWindow::builder().child(&clamp).hscrollbar_policy(gtk::PolicyType::Never).vexpand(true).build();

    let chips = gtk::FlowBox::builder().selection_mode(gtk::SelectionMode::None).max_children_per_line(4).column_spacing(6).row_spacing(6).build();
    let entry = gtk::Entry::builder().hexpand(true).placeholder_text("Write to your coach").max_length(2000).build();
    let send = gtk::Button::with_label("Send");
    send.add_css_class("suggested-action");
    let line = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    line.append(&entry);
    line.append(&send);
    let low = gtk::Box::new(gtk::Orientation::Vertical, 8);
    low.append(&chips);
    low.append(&line);
    let tag = text("Answers come from a model on this PC and can be wrong.", "by-line");
    tag.set_halign(gtk::Align::Center);
    low.append(&tag);
    low.set_margin_top(8);
    low.set_margin_bottom(10);
    low.set_margin_start(16);
    low.set_margin_end(16);
    let low = adw::Clamp::builder().maximum_size(760).child(&low).build();

    let head = adw::HeaderBar::new();
    let set = gtk::Button::builder().icon_name("emblem-system-symbolic").tooltip_text("Coach settings").build();
    head.pack_end(&set);
    let v = adw::ToolbarView::new();
    v.add_top_bar(&head);
    v.set_content(Some(&scroll));
    v.add_bottom_bar(&low);
    let page = adw::NavigationPage::builder().title("Coach").child(&v).build();

    let c = Rc::new(Chat { w: w.clone(), said: RefCell::default(), list, scroll, entry, send, busy: Cell::new(false), stop: RefCell::default() });
    for q in ["How am I doing?", "What should I do today?", "Quiz me on my weak spots", "Explain my next step"] {
        let b = gtk::Button::with_label(q);
        b.add_css_class("pick");
        let c2 = Rc::downgrade(&c);
        b.connect_clicked(move |_| {
            if let Some(c) = c2.upgrade() {
                say(&c, q);
            }
        });
        chips.append(&gtk::FlowBoxChild::builder().child(&b).focusable(false).build());
    }
    let go = {
        let c2 = Rc::downgrade(&c);
        move || {
            let Some(c) = c2.upgrade() else { return };
            if c.busy.get() {
                c.stop.borrow().stop();
            } else {
                let t = c.entry.text().trim().to_string();
                if !t.is_empty() {
                    c.entry.set_text("");
                    say(&c, &t);
                }
            }
        }
    };
    let g = go.clone();
    c.entry.connect_activate(move |_| g());
    c.send.connect_clicked(move |_| go());
    let w2 = Rc::downgrade(w);
    set.connect_clicked(move |_| {
        if let Some(w) = w2.upgrade() {
            setup(&w);
        }
    });
    // An answer that's still coming stops when you leave.
    let c2 = c.clone();
    page.connect_hidden(move |_| c2.stop.borrow().stop());
    w.nav.push(&page);
    c.entry.grab_focus();
}

fn bubble(c: &Chat, who: &str, what: &str) -> gtk::Label {
    let b = gtk::Box::new(gtk::Orientation::Vertical, 2);
    b.add_css_class("bubble");
    b.add_css_class(if who == "user" { "me" } else { "ai" });
    b.set_halign(if who == "user" { gtk::Align::End } else { gtk::Align::Start });
    if who != "user" {
        b.append(&text("COACH \u{b7} AI", "section"));
    }
    let l = text(what, "");
    l.set_selectable(true);
    l.set_focusable(false);
    l.set_max_width_chars(60);
    b.append(&l);
    c.list.append(&b);
    down(c);
    l
}

fn down(c: &Chat) {
    let a = c.scroll.vadjustment();
    glib::idle_add_local_once(move || a.set_value(a.upper()));
}

enum Got {
    Piece(String),
    Status(&'static str),
    Url(String),
    End(Result<(), String>),
}

fn say(c: &Rc<Chat>, what: &str) {
    if c.busy.replace(true) {
        return;
    }
    bubble(c, "user", what);
    c.said.borrow_mut().push(("user".into(), what.to_string()));
    let n = c.said.borrow().len();
    if n > 16 {
        c.said.borrow_mut().drain(..n - 16);
    }
    let out = bubble(c, "assistant", "\u{2026}");
    c.send.set_label("Stop");
    c.send.remove_css_class("suggested-action");
    let stop = coach::Stop::default();
    *c.stop.borrow_mut() = stop.clone();

    let (set, system, said) = {
        let g = c.w.game.borrow();
        (g.save.coach.clone(), coach::system(&g, today()), c.said.borrow().clone())
    };
    let known = c.w.model_url.borrow().clone();
    let (tx, rx) = mpsc::channel::<Got>();
    let child_slot = c.w.model.clone();
    std::thread::spawn(move || {
        let url = if set.gguf.is_empty() {
            set.url.clone()
        } else if !known.is_empty() && coach::ready(&known).is_ok() {
            known
        } else {
            // Start your model, and wait until it has loaded.
            let _ = tx.send(Got::Status("Loading your model\u{2026}"));
            let (child, url) = match coach::start(&set.gguf) {
                Ok(x) => x,
                Err(e) => return drop(tx.send(Got::End(Err(e)))),
            };
            if let Ok(mut slot) = child_slot.lock() {
                if let Some(mut old) = slot.replace(child) {
                    let _ = old.kill();
                    let _ = old.wait();
                }
            }
            let mut up = false;
            for _ in 0..360 {
                let gone = child_slot.lock().ok().and_then(|mut s| s.as_mut().map(|c| c.try_wait().ok().flatten().is_some())).unwrap_or(true);
                if gone || stop.stopped() {
                    break;
                }
                if coach::ready(&url).is_ok() {
                    up = true;
                    break;
                }
                std::thread::sleep(std::time::Duration::from_millis(500));
            }
            if !up {
                let why = if stop.stopped() { "Stopped." } else { "Your model didn't load. Is the file a GGUF, and is there enough memory for it?" };
                return drop(tx.send(Got::End(Err(why.into()))));
            }
            let _ = tx.send(Got::Url(url.clone()));
            url
        };
        let t = tx.clone();
        let r = coach::chat(&url, &system, &said, &stop, move |p| drop(t.send(Got::Piece(p.to_string()))));
        let _ = tx.send(Got::End(r));
    });

    let c = c.clone();
    let whole = RefCell::new(String::new());
    glib::timeout_add_local(std::time::Duration::from_millis(40), move || {
        let mut changed = false;
        loop {
            match rx.try_recv() {
                Ok(Got::Piece(p)) => {
                    whole.borrow_mut().push_str(&p);
                    changed = true;
                }
                Ok(Got::Status(s)) => out.set_label(s),
                Ok(Got::Url(u)) => *c.w.model_url.borrow_mut() = u,
                Ok(Got::End(r)) => {
                    let text = whole.borrow().trim().to_string();
                    match r {
                        Err(e) if text.is_empty() => {
                            out.set_label(&e);
                            out.add_css_class("warm");
                            c.said.borrow_mut().pop();
                        }
                        _ if text.is_empty() => {
                            out.set_label("(stopped)");
                            c.said.borrow_mut().pop();
                        }
                        _ => {
                            out.set_label(&text);
                            c.said.borrow_mut().push(("assistant".into(), text));
                        }
                    }
                    c.busy.set(false);
                    c.send.set_label("Send");
                    c.send.add_css_class("suggested-action");
                    down(&c);
                    return glib::ControlFlow::Break;
                }
                Err(mpsc::TryRecvError::Empty) => break,
                Err(mpsc::TryRecvError::Disconnected) => {
                    c.busy.set(false);
                    c.send.set_label("Send");
                    return glib::ControlFlow::Break;
                }
            }
        }
        if changed {
            out.set_label(whole.borrow().trim_start());
            down(&c);
        }
        glib::ControlFlow::Continue
    });
}

/// Switching the coach on or off, and where its model is.
pub fn setup(w: &Rc<Window>) {
    let set = w.game.borrow().save.coach.clone();
    let b = gtk::Box::new(gtk::Orientation::Vertical, 14);
    b.set_margin_top(6);
    b.set_margin_bottom(20);
    b.set_margin_start(20);
    b.set_margin_end(20);
    b.append(&text(NOTICE, ""));
    let p = adw::PreferencesGroup::builder().title("Where the model is").build();
    let url = adw::EntryRow::builder().title("A model that's already running").text(&set.url).build();
    let file = adw::ActionRow::builder().title("Or a model file for Climb to start").use_markup(false).build();
    file.set_subtitle_lines(2);
    let chosen = Rc::new(RefCell::new(set.gguf.clone()));
    let pick = gtk::Button::builder().label("Choose").valign(gtk::Align::Center).build();
    let none = gtk::Button::builder().icon_name("edit-clear-symbolic").tooltip_text("Don't use a file").valign(gtk::Align::Center).build();
    file.add_suffix(&pick);
    file.add_suffix(&none);
    p.add(&url);
    p.add(&file);
    b.append(&p);
    b.append(&text("llama-server listens on http://127.0.0.1:8080 unless told otherwise, LM Studio on http://127.0.0.1:1234. A model file needs llama-server, which Phosphor Local AI brings along. A small model is plenty for this.", "dim-label"));
    let result = text("", "");
    result.set_visible(false);
    let row = gtk::Box::builder().spacing(10).halign(gtk::Align::Center).build();
    let test = gtk::Button::with_label("Test");
    let off = gtk::Button::with_label("Switch off");
    let on = gtk::Button::with_label(if set.on { "Save" } else { "Switch on" });
    on.add_css_class("suggested-action");
    row.append(&test);
    if set.on {
        row.append(&off);
    }
    row.append(&on);
    b.append(&row);
    b.append(&result);
    let v = adw::ToolbarView::new();
    v.add_top_bar(&adw::HeaderBar::new());
    v.set_content(Some(&gtk::ScrolledWindow::builder().child(&b).hscrollbar_policy(gtk::PolicyType::Never).propagate_natural_height(true).build()));
    let d = adw::Dialog::builder().title("Coach").content_width(520).child(&v).build();

    let show = {
        let (file, url, test, chosen) = (file.clone(), url.clone(), test.clone(), chosen.clone());
        move || {
            let f = chosen.borrow().clone();
            file.set_subtitle(if f.is_empty() { "None chosen" } else { &f });
            url.set_sensitive(f.is_empty());
            test.set_sensitive(f.is_empty());
        }
    };
    show();
    let (s2, c2) = (show.clone(), chosen.clone());
    none.connect_clicked(move |_| {
        c2.borrow_mut().clear();
        s2();
    });
    let (w2, c2) = (w.clone(), chosen.clone());
    pick.connect_clicked(move |_| {
        let f = gtk::FileFilter::new();
        f.set_name(Some("Model files (GGUF)"));
        f.add_pattern("*.gguf");
        let filters = gio::ListStore::new::<gtk::FileFilter>();
        filters.append(&f);
        let fd = gtk::FileDialog::builder().title("Choose a model file").filters(&filters).modal(true).build();
        let (c3, s3) = (c2.clone(), show.clone());
        fd.open(Some(&w2.win), gio::Cancellable::NONE, move |r| {
            if let Some(p) = r.ok().and_then(|f| f.path()) {
                *c3.borrow_mut() = p.to_string_lossy().into_owned();
                s3();
            }
        });
    });
    let (u2, r2) = (url.clone(), result.clone());
    test.connect_clicked(move |t| {
        let u = u2.text().trim().to_string();
        r2.set_visible(true);
        r2.set_label("Asking\u{2026}");
        t.set_sensitive(false);
        let (r3, t3) = (r2.clone(), t.clone());
        work(
            move || coach::ready(&u),
            move |a| {
                t3.set_sensitive(true);
                r3.set_label(&match a {
                    Some(Ok(())) => "A model server answered there.".to_string(),
                    Some(Err(e)) => e,
                    None => "Something went wrong inside Climb. Please try again.".into(),
                });
            },
        );
    });
    let save = |w: &Rc<Window>, d: &adw::Dialog, on: bool, url: String, gguf: String| {
        d.force_close();
        w.stop_model();
        w.change(|g, _| {
            g.save.coach.on = on;
            if on {
                g.save.coach.url = url;
                g.save.coach.gguf = gguf;
            }
            vec![]
        });
        w.nav.pop_to_tag("main");
    };
    let (w2, d2) = (w.clone(), d.clone());
    off.connect_clicked(move |_| {
        save(&w2, &d2, false, String::new(), String::new());
        w2.say("The coach is off");
    });
    let (w2, d2) = (w.clone(), d.clone());
    on.connect_clicked(move |_| {
        let (u, f) = (url.text().trim().to_string(), chosen.borrow().clone());
        if f.is_empty() {
            if let Err(e) = coach::endpoint(&u) {
                result.set_visible(true);
                return result.set_label(&e);
            }
        } else if coach::find_server().is_none() {
            result.set_visible(true);
            return result.set_label("llama-server wasn't found on this PC. Install Phosphor Local AI and let it fetch its engine, or connect to a model that's already running.");
        }
        save(&w2, &d2, true, u, f);
        open(&w2);
    });
    let _ = clear;
    d.present(Some(&w.win));
}
