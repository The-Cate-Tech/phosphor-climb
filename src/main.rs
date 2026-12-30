// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Dennis Walter Godowsky
mod gui;

use phosphor_climb::{selftest, VERSION};

fn main() -> gtk::glib::ExitCode {
    match std::env::args().nth(1).as_deref() {
        None => gui::run(),
        Some("--version") => {
            println!("Phosphor Climb {VERSION} {}", phosphor_climb::STAGE);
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
        Some("--tool-schema") => {
            println!("{}", phosphor_climb::link::schema());
            gtk::glib::ExitCode::SUCCESS
        }
        Some("call") => {
            let tool = std::env::args().nth(2).unwrap_or_default();
            let n = gtk::glib::DateTime::now_local().expect("the clock works");
            let today = phosphor_climb::days::from_ymd(n.year().into(), n.month().into(), n.day_of_month().into());
            let answer = phosphor_climb::link::call(&tool, today);
            println!("{answer}");
            if answer["ok"] == true {
                gtk::glib::ExitCode::SUCCESS
            } else {
                gtk::glib::ExitCode::FAILURE
            }
        }
        Some("link") => match std::env::args().nth(2).as_deref() {
            Some(how @ ("on" | "off")) => match phosphor_climb::link::switch(how == "on") {
                Ok(t) => {
                    println!("{t}");
                    gtk::glib::ExitCode::SUCCESS
                }
                Err(e) => {
                    eprintln!("{e}");
                    gtk::glib::ExitCode::FAILURE
                }
            },
            _ => {
                println!("{}", if phosphor_climb::link::is_on() { "on" } else { "off" });
                gtk::glib::ExitCode::SUCCESS
            }
        },
        Some(a) => {
            let help = "Phosphor Climb: get certified, one step at a time.\n\n  phosphor-climb             open the window\n  phosphor-climb --selftest  check that this copy works\n  phosphor-climb link on     let Phosphor Local AI read your progress (off, status)\n  phosphor-climb call TOOL   what a linked model may ask: status, trail\n  phosphor-climb --tool-schema\n  phosphor-climb --version";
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
