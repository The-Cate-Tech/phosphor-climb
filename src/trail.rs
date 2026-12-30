// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Dennis Walter Godowsky
//! What there is to climb. All of it comes from data/trail.json, so a change at Red Hat
//! is an edit there, not here.
use serde::Deserialize;

#[derive(Clone, Copy, Debug, PartialEq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    Course,
    Do,
    Skill,
    Exam,
}

#[derive(Clone, Copy, Debug, PartialEq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Route {
    Main,
    Side,
    Bonus,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Step {
    pub id: String,
    pub title: String,
    pub why: String,
    pub xp: u32,
    pub kind: Kind,
    /// Red Hat's level, 1 to 5. Exams from elsewhere have none.
    pub level: Option<u8>,
    pub url: Option<String>,
    #[serde(default)]
    pub drills: Vec<String>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Camp {
    pub id: String,
    pub name: String,
    pub route: Route,
    pub about: String,
    pub steps: Vec<Step>,
}

/// Red Hat awards these by itself once the exams are there, and so does Climb.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Title {
    pub id: String,
    pub name: String,
    pub all: Vec<String>,
    #[serde(default)]
    pub any: Vec<String>,
    #[serde(default)]
    pub count: usize,
    pub xp: u32,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Boss {
    pub id: String,
    pub name: String,
    pub about: String,
    pub count: usize,
    pub minutes: i64,
    pub xp: u32,
    /// Percent of drills that must pass
    pub pass: usize,
    #[serde(default)]
    pub must: Vec<String>,
    pub from: Vec<String>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Trail {
    /// The day the exam list was last compared with Red Hat's site
    pub checked: String,
    pub camps: Vec<Camp>,
    pub titles: Vec<Title>,
    pub bosses: Vec<Boss>,
}

impl Trail {
    pub fn load() -> Trail {
        serde_json::from_str(include_str!("../data/trail.json")).expect("data/trail.json is checked by the tests")
    }
    pub fn steps(&self) -> impl Iterator<Item = &Step> {
        self.camps.iter().flat_map(|c| &c.steps)
    }
    pub fn step(&self, id: &str) -> Option<&Step> {
        self.steps().find(|s| s.id == id)
    }
    pub fn title(&self, id: &str) -> Option<&Title> {
        self.titles.iter().find(|t| t.id == id)
    }
    pub fn boss(&self, id: &str) -> Option<&Boss> {
        self.bosses.iter().find(|b| b.id == id)
    }
}
