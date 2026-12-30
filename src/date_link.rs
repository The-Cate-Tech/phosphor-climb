// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Dennis Walter Godowsky
//! Phosphor Date, over its own connection (phosphor-date/docs/BUS.md). Climb can only
//! propose: Date opens its editor and you press Save there.
use crate::days::{iso, parse_iso, Day};
use serde_json::{json, Value};
use std::io::{BufRead, BufReader, Read, Write};
use std::os::unix::net::UnixStream;
use std::path::PathBuf;
use std::time::Duration;

/// Every event Climb proposes starts with this, which is also how it finds them again.
pub const PREFIX: &str = "Climb: ";

pub fn sockets() -> Vec<PathBuf> {
    let Some(base) = std::env::var_os("XDG_RUNTIME_DIR").map(PathBuf::from) else { return vec![] };
    vec![base.join("phosphor-date.sock"), base.join("app/io.github.the_cate_tech.PhosphorDate/phosphor-date.sock")]
}

const OFF: &str = "Phosphor Date isn't answering. Open it and switch on Settings \u{2192} Phosphor \u{2192} Allow suggestions, then try again. It needs version 0.2.0 or newer.";

fn ask(tool: &str, args: Value, wait: Duration) -> Result<Value, String> {
    let s = sockets().into_iter().find_map(|p| UnixStream::connect(p).ok()).ok_or(OFF)?;
    let odd = |e: std::io::Error| format!("The connection to Phosphor Date broke: {e}");
    s.set_read_timeout(Some(wait)).map_err(odd)?;
    s.set_write_timeout(Some(Duration::from_secs(5))).map_err(odd)?;
    let line = json!({"id": 1, "tool": tool, "args": args}).to_string() + "\n";
    (&s).write_all(line.as_bytes()).map_err(odd)?;
    let mut answer = String::new();
    BufReader::new((&s).take(1 << 20)).read_line(&mut answer).map_err(odd)?;
    let v: Value = serde_json::from_str(&answer).map_err(|_| "Phosphor Date closed before answering.".to_string())?;
    if v["ok"] == true {
        Ok(v["result"].clone())
    } else {
        Err(format!("Phosphor Date said no: {}", v["error"].as_str().unwrap_or("no reason given")))
    }
}

/// Opens Date's editor. True when you saved it there. Waits as long as the editor is open.
pub fn propose(title: &str, day: Day, exam: bool) -> Result<bool, String> {
    let args = json!({
        "title": format!("{PREFIX}{title}"), "date": iso(day), "tags": ["climb", if exam { "exam" } else { "study" }],
        "source": "Phosphor Climb", "reason": if exam { "exam day" } else { "a due date you set" },
    });
    Ok(ask("propose_event", args, Duration::from_secs(1800))?["saved"] == true)
}

/// Climb's events in Date, so a day you move there moves here too.
pub fn events() -> Result<Vec<(String, Day)>, String> {
    let r = ask("search", json!({"query": PREFIX.trim()}), Duration::from_secs(5))?;
    let items = r["items"].as_array().cloned().unwrap_or_default();
    Ok(items.iter().filter_map(|i| Some((i["title"].as_str()?.strip_prefix(PREFIX)?.to_string(), parse_iso(i["date"].as_str()?)?))).collect())
}
