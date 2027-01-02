// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Dennis Walter Godowsky
//! Phosphor Climb: certifications as a mountain. Everything but the window lives here.
pub mod coach;
pub mod date_link;
pub mod days;
pub mod drills;
pub mod flash;
pub mod game;
pub mod link;
pub mod selftest;
pub mod store;
pub mod trail;
pub mod update;
mod update_check;

pub const APP_ID: &str = "io.github.the_cate_tech.PhosphorClimb";
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
pub const BYLINE: &str = "By Dennis Godowsky, a.k.a. Cate-Tech";
/// Shown next to the version until the app has earned a 1.0. BETA.md says why.
pub const STAGE: &str = "beta";
