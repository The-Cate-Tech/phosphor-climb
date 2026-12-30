// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Dennis Walter Godowsky
//! `phosphor-climb --selftest`: does this copy work? No window, no network, and your own
//! progress isn't touched.
use crate::{days, drills, game::*, store};

pub fn run() -> Result<Vec<&'static str>, String> {
    let mut ok = vec![];
    let mut need = |b: bool, what: &'static str| {
        if b {
            ok.push(what);
            Ok(())
        } else {
            Err(format!("FAILED: {what}"))
        }
    };
    let today = days::from_ymd(2027, 1, 4);
    let mut g = Game::new(Save::default());
    let ids: Vec<&str> = g.trail.steps().map(|s| s.id.as_str()).collect();
    need(ids.len() > 40 && g.drills.drills.len() > 20, "the trail and the drills load")?;
    for id in ["ex200", "ex342", "ex415", "ex442", "ex436"] {
        g.finish(id, today, today);
    }
    need(g.done("rhce-el") && g.done("rhca-el") && !g.done("rhce-ansible"), "titles follow from the exams")?;
    let d: Vec<drills::Drill> = g.drills.drills.iter().filter_map(|d| g.drills.deal(&d.id, 7)).collect();
    need(d.len() == g.drills.drills.len(), "every drill can be dealt")?;
    let dir = std::env::temp_dir().join(format!("phosphor-climb-selftest-{}", std::process::id()));
    let f = dir.join("climb.json");
    let round = store::save(&f, &g.save).is_ok() && store::load(&f).is_ok_and(|(s, _)| s == g.save);
    let _ = std::fs::remove_dir_all(&dir);
    need(round, "progress is saved and read back")?;
    let bank = crate::flash::Bank::load();
    need(bank.cards.len() > 100 && bank.deck(&g.save.flash_miss, 3).len() == bank.cards.len(), "the flash questions load")?;
    Ok(ok)
}
