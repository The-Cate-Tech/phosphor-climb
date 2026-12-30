// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Dennis Walter Godowsky
//! The window. It shows what the game says and asks it to do things; no rules live here.
mod chat;
mod dialogs;
mod fight;
mod flashui;
mod fx;
mod mountain;
mod pages;
mod theme;
mod window;

use adw::prelude::*;
use gtk::{gio, glib};
use phosphor_climb::APP_ID;
use std::cell::RefCell;
use std::rc::Rc;

thread_local! {
    static WINDOW: RefCell<Option<Rc<window::Window>>> = const { RefCell::new(None) };
}

/// Slow work off the window's thread, the result back on it.
pub fn work<T: Send + 'static>(job: impl FnOnce() -> T + Send + 'static, done: impl FnOnce(Option<T>) + 'static) {
    glib::spawn_future_local(async move { done(gio::spawn_blocking(job).await.ok()) });
}

pub fn run() -> glib::ExitCode {
    if unsafe { libc::geteuid() } == 0 {
        eprintln!("Phosphor Climb doesn't run as root, and doesn't need to. Start it as yourself.");
        return glib::ExitCode::from(2);
    }
    glib::set_prgname(Some(APP_ID));
    glib::set_application_name("Phosphor Climb");
    let app = adw::Application::builder().application_id(APP_ID).build();
    app.connect_startup(|_| gtk::Window::set_default_icon_name(APP_ID));
    app.connect_activate(|a| {
        let have = WINDOW.with(|w| w.borrow().clone());
        let w = match have {
            Some(w) => w,
            None => match window::Window::open(a) {
                Ok(w) => {
                    WINDOW.with(|x| *x.borrow_mut() = Some(w.clone()));
                    w
                }
                Err(e) => {
                    let d = adw::AlertDialog::new(Some("Climb can't open your progress"), Some(&e));
                    d.add_response("ok", "Close");
                    let win = adw::ApplicationWindow::builder().application(a).title("Phosphor Climb").default_width(480).default_height(300).build();
                    win.present();
                    let w = win.clone();
                    d.connect_response(None, move |_, _| w.close());
                    d.present(Some(&win));
                    return;
                }
            },
        };
        w.win.present();
    });
    app.connect_shutdown(|_| {
        if let Some(w) = WINDOW.with(|w| w.borrow_mut().take()) {
            w.stop_model();
        }
    });
    app.run_with_args::<&str>(&[])
}
