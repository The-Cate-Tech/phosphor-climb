// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Dennis Walter Godowsky
mod gui;

use phosphor_climb::{selftest, VERSION};

fn main() -> gtk::glib::ExitCode {
    match std::env::args().nth(1).as_deref() {
        None => gui::run(),
        Some("--version") => {
            println!("Phosphor Climb {VERSION}");
            gtk::glib::ExitCode::SUCCESS
        }
        Some("--selftest") => match selftest::run() {
            Ok(l) => {
                l.iter().for_each(|l| println!("ok: {l}"));
                gtk::glib::ExitCode::SUCCESS
            }
            Err(e) => {
                eprintln!("{e}");
                gtk::glib::ExitCode::FAILURE
            }
        },
        Some(a) => {
            let help = "Phosphor Climb: get certified, one step at a time.\n\n  phosphor-climb             open the window\n  phosphor-climb --selftest  check that this copy works\n  phosphor-climb --version";
            if a == "--help" {
                println!("{help}");
                gtk::glib::ExitCode::SUCCESS
            } else {
                eprintln!("No such option: {a}\n\n{help}");
                gtk::glib::ExitCode::from(2)
            }
        }
    }
}
