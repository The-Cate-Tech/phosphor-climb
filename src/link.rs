// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Dennis Walter Godowsky
//! The connector for Phosphor Local AI (the contract is docs/CONNECTOR.md in
//! phosphor-doctor). Climb's tools only read. Off until `phosphor-climb link on`.
use crate::game::Game;
use crate::{coach, days, store};
use serde_json::{json, Value};

pub fn schema() -> Value {
    let none = json!({"type": "object", "properties": {}, "required": []});
    json!([
        {"type": "function", "function": {"name": "status", "description": "How the user's certification climb is going: rank, XP, streak, this week's study time, their next step, dates and today's quests. Only reads.", "parameters": none}},
        {"type": "function", "function": {"name": "trail", "description": "The camps on the user's trail with how many steps of each are done. Only reads.", "parameters": none}},
    ])
}

pub fn is_on() -> bool {
    store::file().with_file_name("link").exists()
}

/// `on` needs a person at a keyboard: a model must not be able to switch itself on.
pub fn switch(on: bool) -> Result<&'static str, String> {
    let f = store::file().with_file_name("link");
    if !on {
        let _ = std::fs::remove_file(f);
        return Ok("Off. Local models can't read your progress.");
    }
    if unsafe { libc::isatty(0) } != 1 {
        return Err("Type this yourself in a terminal. It can't be switched on by a program.".into());
    }
    std::fs::create_dir_all(f.parent().unwrap_or(std::path::Path::new("/"))).and_then(|_| std::fs::write(&f, "on\n")).map_err(|e| e.to_string())?;
    Ok("On. A local model you use through Phosphor Local AI can now read your rank, XP, streak, next step and dates. It can't change anything. Models make mistakes: check what they tell you.")
}

pub fn call(tool: &str, today: days::Day) -> Value {
    if !is_on() {
        return json!({"ok": false, "error": "Switched off. The user can allow it by typing: phosphor-climb link on"});
    }
    let save = match store::load_only(&store::file()) {
        Ok(s) => s,
        Err(e) => return json!({"ok": false, "error": e}),
    };
    let (g, _) = Game::open(save, &store::packs());
    match tool {
        "status" => json!({"ok": true, "result": {"facts": coach::facts(&g, today)}}),
        "trail" => {
            let camps: Vec<Value> =
                g.trail.camps.iter().map(|c| json!({"camp": c.name, "about": c.about, "done": g.camp(&c.id).0, "of": g.camp(&c.id).1})).collect();
            json!({"ok": true, "result": {"camps": camps}})
        }
        _ => json!({"ok": false, "error": format!("No such tool: {tool}. There are: status, trail")}),
    }
}
