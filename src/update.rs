// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Dennis Walter Godowsky
//! "Check for updates", the suite's way: ask the system's package service, only when the
//! person clicks. Checking installs nothing; installing happens in the software manager.
use crate::update_check;
pub use crate::update_check::open_software;

const PACKAGE: &str = "phosphor-climb";

#[derive(Debug, PartialEq)]
pub enum Update {
    Newest,
    Ready(String),
    NotFromRpm,
    Trouble(String),
}

pub fn check() -> Update {
    if !update_check::installed(PACKAGE) {
        return Update::NotFromRpm;
    }
    match update_check::check(PACKAGE) {
        Ok(None) => Update::Newest,
        Ok(Some(v)) => Update::Ready(v),
        Err(e) => Update::Trouble(e),
    }
}
