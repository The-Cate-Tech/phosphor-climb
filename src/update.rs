// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Dennis Walter Godowsky
//! "Check for updates", the suite's way: ask dnf about the Phosphor repository, only when
//! the person clicks. Checking installs nothing; installing happens in Software.
use std::process::Command;

#[derive(Debug, PartialEq)]
pub enum Update {
    Newest,
    Ready(String),
    NotFromRpm,
    Trouble(String),
}

pub fn read(code: Option<i32>, out: &str, err: &str) -> Update {
    match code {
        Some(0) => Update::Newest,
        Some(100) => Update::Ready(
            out.lines().find(|l| l.starts_with("phosphor-climb")).and_then(|l| l.split_whitespace().nth(1)).unwrap_or("a newer version").to_string(),
        ),
        _ => Update::Trouble(err.lines().rev().find(|l| !l.trim().is_empty()).unwrap_or("dnf couldn't check.").trim().to_string()),
    }
}

pub fn check() -> Update {
    if !Command::new("rpm").args(["-q", "phosphor-climb"]).output().is_ok_and(|o| o.status.success()) {
        return Update::NotFromRpm;
    }
    let ask = |repos: &[&str]| {
        let mut c = Command::new("dnf");
        c.args(["-q", "--assumeno", "check-update", "--refresh"]).args(repos).arg("phosphor-climb").env("LC_ALL", "C");
        c.output().map(|o| read(o.status.code(), &String::from_utf8_lossy(&o.stdout), &String::from_utf8_lossy(&o.stderr)))
    };
    match ask(&["--disablerepo=*", "--enablerepo=phosphor"]) {
        Ok(Update::Trouble(_)) | Err(_) => ask(&[]).unwrap_or_else(|e| Update::Trouble(e.to_string())),
        Ok(u) => u,
    }
}
