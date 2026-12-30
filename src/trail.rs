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
    /// Add-on packs: one JSON file each, shown as a bonus camp (docs/PACKS.md). A pack
    /// that doesn't read right is left out and named in the answer.
    pub fn add_packs(&mut self, dir: &std::path::Path) -> Vec<String> {
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct PackStep {
            title: String,
            #[serde(default)]
            why: String,
            xp: u32,
            url: Option<String>,
            kind: Option<Kind>,
        }
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Pack {
            name: String,
            #[serde(default)]
            about: String,
            steps: Vec<PackStep>,
        }
        let all = std::fs::read_dir(dir).into_iter().flatten().flatten().map(|e| e.path());
        let mut files: Vec<_> = all.filter(|p| p.extension().is_some_and(|x| x == "json")).collect();
        files.sort();
        let mut trouble = vec![];
        for f in files.into_iter().take(20) {
            let name = f.file_name().unwrap_or_default().to_string_lossy().into_owned();
            let stem: String = name.trim_end_matches(".json").chars().filter(|c| c.is_ascii_alphanumeric() || *c == '-').take(40).collect();
            let read =
                std::fs::read_to_string(&f).map_err(|e| e.to_string()).and_then(|t| serde_json::from_str::<Pack>(&t).map_err(|e| e.to_string()));
            let p = match read {
                Ok(p) if !stem.is_empty() && !p.steps.is_empty() && p.steps.len() <= 200 => p,
                Ok(_) => {
                    trouble.push(format!("{name}: a pack needs a plain file name and 1 to 200 steps"));
                    continue;
                }
                Err(e) => {
                    trouble.push(format!("{name}: {e}"));
                    continue;
                }
            };
            let short = |s: &str, n: usize| s.chars().take(n).collect::<String>();
            let steps = p.steps.iter().enumerate().map(|(n, s)| Step {
                id: format!("pack-{stem}-{}", n + 1),
                title: short(&s.title, 120),
                why: short(&s.why, 400),
                xp: s.xp.clamp(10, 5000),
                kind: s.kind.filter(|k| *k != Kind::Skill).unwrap_or(Kind::Do),
                level: None,
                url: s.url.clone().filter(|u| u.starts_with("https://")),
                drills: vec![],
            });
            self.camps.push(Camp {
                id: format!("pack-{stem}"),
                name: short(&p.name, 60),
                route: Route::Bonus,
                about: short(&p.about, 200),
                steps: steps.collect(),
            });
        }
        trouble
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
