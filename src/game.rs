// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Dennis Walter Godowsky
//! The rules. XP is never stored as a number: it is the sum of the log, so it can always
//! be explained and taken back.
use crate::days::{self, Day};
use crate::drills::{Dice, Drills};
use crate::trail::{Kind, Route, Step, Trail};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

pub const SAVE_VERSION: u32 = 2;
/// XP a day from flash rounds. Past it they still train you, and still count for quests.
pub const FLASH_CAP: u32 = 200;
pub const QUEST_XP: u32 = 30;
/// Where you're headed: its id, its short name, and the exam whose date sets the pace
pub const SUMMITS: [(&str, &str, &str); 3] = [("ex200", "RHCSA", "ex200"), ("rhce-el", "RHCE", "ex342"), ("rhca-el", "RHCA", "")];
/// Minutes of study a day that earn XP. More is logged, but resting pays better.
pub const STUDY_CAP: i64 = 180;
pub const MAX_REST: u32 = 2;

pub const RANKS: [(u32, &str); 10] = [
    (0, "Valley Walker"),
    (250, "Trailhead"),
    (750, "Hiker"),
    (1500, "Scrambler"),
    (3000, "Climber"),
    (5000, "Lead Climber"),
    (8500, "Alpinist"),
    (14000, "Expedition Leader"),
    (22000, "High Camp"),
    (32000, "Summiter"),
];

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum What {
    Step,
    Title,
    Drill,
    Boss,
    Study,
    Week,
    Tried,
    Flash,
    Quest,
    Cache,
    Own,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Entry {
    pub day: Day,
    pub what: What,
    pub id: String,
    pub text: String,
    pub xp: u32,
    #[serde(default)]
    pub mins: i64,
}

/// A drill or a boss fight that's going on.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Active {
    pub boss: Option<String>,
    pub drills: Vec<String>,
    pub seed: u64,
    /// Seconds since 1970
    pub started: i64,
    pub boot: String,
    pub machine: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", content = "at", rename_all = "lowercase")]
pub enum Goal {
    Step(String),
    Title(String),
    Boss(String),
    Xp(u32),
    Streak(u32),
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Reward {
    pub name: String,
    pub goal: Goal,
    pub earned: Option<Day>,
    pub taken: Option<Day>,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Due {
    pub day: Day,
    /// Saved in Phosphor Date, as far as Climb knows
    pub in_date: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Save {
    pub version: u32,
    pub log: Vec<Entry>,
    pub done: BTreeMap<String, Day>,
    pub due: BTreeMap<String, Due>,
    pub badges: BTreeMap<String, Day>,
    pub rewards: Vec<Reward>,
    /// Weekly goal in minutes, from the week it was set
    pub goals: BTreeMap<i64, i64>,
    pub off: BTreeSet<i64>,
    pub active: Option<Active>,
    pub vm: String,
    pub look: String,
    pub deals: u64,
    pub summit: String,
    pub flash_best: u32,
    /// How often each flash card went wrong lately; those come back sooner
    pub flash_miss: BTreeMap<String, u32>,
    pub own: Vec<Own>,
    pub own_next: u64,
    pub coach: CoachSet,
}

/// A step of your own
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Own {
    pub id: u64,
    pub title: String,
    pub xp: u32,
    pub done: Option<Day>,
}

/// The local model, if you use one. Off until you switch it on.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct CoachSet {
    pub on: bool,
    /// A model server that's already running on this PC
    pub url: String,
    /// Or a GGUF file for Climb to start itself
    pub gguf: String,
}

impl Default for CoachSet {
    fn default() -> CoachSet {
        CoachSet { on: false, url: "http://127.0.0.1:8080".into(), gguf: String::new() }
    }
}

pub struct Quest {
    pub id: &'static str,
    pub text: &'static str,
    pub done: bool,
}

impl Default for Save {
    fn default() -> Save {
        Save {
            version: SAVE_VERSION,
            log: vec![],
            done: BTreeMap::new(),
            due: BTreeMap::new(),
            badges: BTreeMap::new(),
            rewards: vec![],
            goals: BTreeMap::new(),
            off: BTreeSet::new(),
            active: None,
            vm: String::new(),
            look: "modern".into(),
            deals: 0,
            summit: "ex200".into(),
            flash_best: 0,
            flash_miss: BTreeMap::new(),
            own: vec![],
            own_next: 1,
            coach: CoachSet::default(),
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Streak {
    pub weeks: u32,
    pub best: u32,
    pub rest: u32,
}

/// Something to celebrate.
#[derive(Clone, Debug, PartialEq)]
pub struct News {
    pub title: String,
    pub text: String,
    /// Big ones get a window of their own
    pub big: bool,
}

pub struct Badge {
    pub id: &'static str,
    pub name: &'static str,
    pub how: &'static str,
    test: fn(&Game, &Streak) -> bool,
}

pub const BADGES: [Badge; 19] = [
    Badge { id: "boots", name: "Boots On", how: "Finish your first step", test: |g, _| !g.save.done.is_empty() },
    Badge { id: "rope", name: "First Rope", how: "Pass a checked drill", test: |g, _| g.drills_passed() >= 1 },
    Badge { id: "ten", name: "Ten Knots", how: "Pass 10 different drills", test: |g, _| g.drills_passed() >= 10 },
    Badge { id: "all", name: "Every Knot There Is", how: "Pass every drill", test: |g, _| g.drills_passed() >= g.drills.drills.len() },
    Badge {
        id: "again",
        name: "Muscle Memory",
        how: "Pass the same drill five times",
        test: |g, _| g.drills.drills.iter().any(|d| g.passes(&d.id) >= 5),
    },
    Badge { id: "boss", name: "Giant Killer", how: "Beat a boss", test: |g, _| g.trail.bosses.iter().any(|b| g.beaten(&b.id)) },
    Badge { id: "dragon", name: "Dragon Down", how: "Beat the Ridge Dragon", test: |g, _| g.beaten("rhcsa") },
    Badge { id: "month", name: "Steady", how: "A streak of 4 weeks", test: |_, s| s.best >= 4 },
    Badge { id: "quarter", name: "Unshakable", how: "A streak of 12 weeks", test: |_, s| s.best >= 12 },
    Badge { id: "hundred", name: "100 Hours", how: "Log 100 hours", test: |g, _| g.minutes() >= 6000 },
    Badge { id: "showed", name: "Showed Up", how: "Sit an exam, pass or not", test: |g, _| g.sat_any() },
    Badge {
        id: "fell",
        name: "Fell, Got Up",
        how: "Pass an exam you once didn't",
        test: |g, _| g.save.log.iter().any(|e| e.what == What::Tried && g.done(&e.id)),
    },
    Badge { id: "rhcsa", name: "RHCSA", how: "Pass EX200", test: |g, _| g.done("ex200") },
    Badge {
        id: "rhce",
        name: "RHCE",
        how: "Earn an RHCE on any route",
        test: |g, _| g.trail.titles.iter().any(|t| t.id.starts_with("rhce") && g.done(&t.id)),
    },
    Badge {
        id: "rhca",
        name: "RHCA",
        how: "Earn an RHCA on any route",
        test: |g, _| g.trail.titles.iter().any(|t| t.id.starts_with("rhca") && g.done(&t.id)),
    },
    Badge {
        id: "other",
        name: "Other Peaks",
        how: "Get certified somewhere else too",
        test: |g, _| g.trail.camps.iter().filter(|c| c.id == "other").flat_map(|c| &c.steps).any(|s| g.done(&s.id)),
    },
    Badge { id: "quick", name: "Quick Hands", how: "Get 12 right in one flash round", test: |g, _| g.flashes().any(|f| f.0 >= 12) },
    Badge { id: "roll", name: "On a Roll", how: "A combo of 10 in a flash round", test: |g, _| g.flashes().any(|f| f.2 >= 10) },
    Badge { id: "cache", name: "First Cache", how: "Finish all three daily quests", test: |g, _| g.save.log.iter().any(|e| e.what == What::Cache) },
];

pub struct Game {
    pub trail: Trail,
    pub drills: Drills,
    pub save: Save,
}

fn plural(n: i64, one: &str) -> String {
    if n == 1 {
        format!("1 {one}")
    } else {
        format!("{n} {one}s")
    }
}

pub fn hours(mins: i64) -> String {
    match (mins / 60, mins % 60) {
        (0, m) => format!("{m} min"),
        (h, 0) => format!("{h} h"),
        (h, m) => format!("{h} h {m} min"),
    }
}

impl Game {
    pub fn new(save: Save) -> Game {
        Game { trail: Trail::load(), drills: Drills::load(), save }
    }
    /// With the add-on packs in `dir`, and what was wrong with any of them
    pub fn open(save: Save, dir: &std::path::Path) -> (Game, Vec<String>) {
        let mut g = Game::new(save);
        let trouble = g.trail.add_packs(dir);
        (g, trouble)
    }

    // ---- looking

    pub fn xp(&self) -> u32 {
        self.save.log.iter().map(|e| e.xp).sum()
    }
    pub fn minutes(&self) -> i64 {
        self.save.log.iter().map(|e| e.mins).sum()
    }
    /// Rank number, its name, where it began, and where the next one begins
    pub fn rank(&self) -> (usize, &'static str, u32, Option<u32>) {
        let xp = self.xp();
        let n = RANKS.iter().rposition(|r| xp >= r.0).unwrap_or(0);
        (n + 1, RANKS[n].1, RANKS[n].0, RANKS.get(n + 1).map(|r| r.0))
    }
    pub fn done(&self, id: &str) -> bool {
        self.save.done.contains_key(id)
    }
    pub fn passes(&self, drill: &str) -> usize {
        self.save.log.iter().filter(|e| e.what == What::Drill && e.id == drill).count()
    }
    pub fn drills_passed(&self) -> usize {
        self.drills.drills.iter().filter(|d| self.passes(&d.id) > 0).count()
    }
    pub fn beaten(&self, boss: &str) -> bool {
        self.save.log.iter().any(|e| e.what == What::Boss && e.id == boss)
    }
    fn sat_any(&self) -> bool {
        self.save.log.iter().any(|e| e.what == What::Tried) || self.trail.steps().any(|s| s.kind == Kind::Exam && self.done(&s.id))
    }
    /// Done and all steps of a camp. The Heights are full at three.
    pub fn camp(&self, id: &str) -> (usize, usize) {
        let Some(c) = self.trail.camps.iter().find(|c| c.id == id) else { return (0, 0) };
        let n = c.steps.iter().filter(|s| self.done(&s.id)).count();
        if id == "heights" {
            (n.min(3), 3)
        } else {
            (n, c.steps.len())
        }
    }
    /// How far through a camp you are, 0 to 1. The exam settles it: whoever holds the RHCSA
    /// doesn't have to tick off how they studied for it.
    pub fn reached(&self, id: &str) -> f64 {
        let proof: &[&str] = match id {
            "base" => &["ex200", "ex342"],
            "rhcsa" => &["ex200"],
            "wall" => &["ex342"],
            _ => &[],
        };
        let (n, of) = self.camp(id);
        if proof.iter().any(|e| self.done(e)) {
            1.0
        } else {
            n as f64 / of.max(1) as f64
        }
    }
    /// The next thing on the main route, in order
    pub fn next(&self) -> Option<&Step> {
        let main = self.trail.camps.iter().filter(|c| c.route == Route::Main);
        main.filter(|c| self.reached(&c.id) < 1.0).flat_map(|c| &c.steps).find(|s| !self.done(&s.id))
    }
    /// The boss to suggest: the first not beaten
    pub fn next_boss(&self) -> Option<&crate::trail::Boss> {
        self.trail.bosses.iter().find(|b| !self.beaten(&b.id))
    }
    pub fn goal(&self, week: i64) -> i64 {
        self.save.goals.range(..=week).next_back().map_or(180, |g| *g.1)
    }
    pub fn week_minutes(&self, week: i64) -> i64 {
        self.save.log.iter().filter(|e| days::week(e.day) == week).map(|e| e.mins).sum()
    }
    /// A missed week uses up a rest week if there is one. Every fourth good week earns
    /// one back. A week marked off doesn't count either way.
    pub fn streak(&self, today: Day) -> Streak {
        self.streak_at(days::week(today))
    }
    fn streak_at(&self, now: i64) -> Streak {
        let mut s = Streak { weeks: 0, best: 0, rest: 1 };
        let Some(first) = self.save.log.iter().filter(|e| e.mins > 0).map(|e| days::week(e.day)).min() else { return s };
        for w in first..=now {
            if self.save.off.contains(&w) {
                continue;
            }
            if self.week_minutes(w) >= self.goal(w) {
                s.weeks += 1;
                s.best = s.best.max(s.weeks);
                if s.weeks.is_multiple_of(4) {
                    s.rest = (s.rest + 1).min(MAX_REST);
                }
            } else if w == now || s.weeks == 0 {
                // This week isn't over, and there's nothing to protect yet.
            } else if s.rest > 0 {
                s.rest -= 1;
            } else {
                s.weeks = 0;
            }
        }
        s
    }
    pub fn goal_met(&self, g: &Goal, best: u32) -> bool {
        match g {
            Goal::Step(id) | Goal::Title(id) => self.done(id),
            Goal::Boss(id) => self.beaten(id),
            Goal::Xp(n) => self.xp() >= *n,
            Goal::Streak(n) => best >= *n,
        }
    }
    pub fn goal_text(&self, g: &Goal) -> String {
        match g {
            Goal::Step(id) => self.trail.step(id).map_or(id.clone(), |s| s.title.clone()),
            Goal::Title(id) => format!("Earn {}", self.trail.title(id).map_or(id.as_str(), |t| &t.name)),
            Goal::Boss(id) => format!("Beat {}", self.trail.boss(id).map_or(id.as_str(), |b| &b.name)),
            Goal::Xp(n) => format!("Reach {n} XP"),
            Goal::Streak(n) => format!("Keep a streak of {}", plural((*n).into(), "week")),
        }
    }
    /// Due dates and certificates that run out, soonest first
    pub fn dates(&self) -> Vec<(Day, String, String)> {
        let mut v: Vec<_> = self
            .save
            .due
            .iter()
            .filter(|(id, _)| !self.done(id))
            .filter_map(|(id, d)| Some((d.day, id.clone(), self.trail.step(id)?.title.clone())))
            .collect();
        v.sort();
        v
    }
    /// Red Hat certifications are good for three years.
    pub fn renewals(&self) -> Vec<(Day, String)> {
        let red_hat = self.trail.steps().filter(|s| s.level.is_some());
        let mut v: Vec<_> =
            red_hat.filter_map(|s| Some((days::three_years(*self.save.done.get(&s.id)?), s.title.trim_start_matches("Pass ").to_string()))).collect();
        v.sort();
        v
    }

    /// Flash rounds played: right answers, questions asked, best combo, and the day
    pub fn flashes(&self) -> impl Iterator<Item = (u32, u32, u32, Day)> + '_ {
        self.save.log.iter().filter(|e| e.what == What::Flash).map(|e| {
            let mut p = e.id.split('/').map(|x| x.parse().unwrap_or(0));
            (p.next().unwrap_or(0), p.next().unwrap_or(0), p.next().unwrap_or(0), e.day)
        })
    }
    /// Three small things for today, the same all day
    pub fn quests(&self, today: Day) -> Vec<Quest> {
        let on = |w: What| self.save.log.iter().any(|e| e.day == today && e.what == w);
        let rounds: Vec<_> = self.flashes().filter(|f| f.3 == today).collect();
        let mins: i64 = self.save.log.iter().filter(|e| e.day == today).map(|e| e.mins).sum();
        let mut pool = vec![
            Quest { id: "flash8", text: "Get 8 right in one flash round", done: rounds.iter().any(|f| f.0 >= 8) },
            Quest { id: "combo5", text: "Hit a combo of 5 in a flash round", done: rounds.iter().any(|f| f.2 >= 5) },
            Quest { id: "study25", text: "Log 25 minutes of study", done: mins >= 25 },
            Quest { id: "flash2", text: "Play two flash rounds", done: rounds.len() >= 2 },
            Quest { id: "step", text: "Finish a step, or a step of your own", done: on(What::Step) || on(What::Own) },
        ];
        if !self.save.vm.is_empty() {
            pool.push(Quest { id: "drill", text: "Pass a checked drill", done: on(What::Drill) });
        }
        // What was already paid today stays, even if the pool changed since.
        let paid: Vec<&str> = self.save.log.iter().filter(|e| e.day == today && e.what == What::Quest).map(|e| e.id.as_str()).collect();
        let mut got: Vec<Quest> = vec![];
        let mut i = 0;
        while i < pool.len() {
            if paid.contains(&pool[i].id) {
                got.push(pool.remove(i))
            } else {
                i += 1
            }
        }
        let mut dice = Dice((today as u64).wrapping_mul(7919));
        while got.len() < 3 && !pool.is_empty() {
            got.push(pool.swap_remove(dice.roll(pool.len())));
        }
        got.truncate(3);
        got
    }
    pub fn cache_found(&self, today: Day) -> Option<u32> {
        self.save.log.iter().find(|e| e.what == What::Cache && e.day == today).map(|e| e.xp)
    }
    pub fn summit(&self) -> (&'static str, &'static str, &'static str) {
        SUMMITS.iter().copied().find(|s| s.0 == self.save.summit).unwrap_or(SUMMITS[0])
    }
    /// Steps still open on the way to your summit
    pub fn summit_left(&self) -> usize {
        let camps: &[&str] = match self.summit().0 {
            "ex200" => &["base", "rhcsa"],
            "rhce-el" => &["base", "rhcsa", "wall"],
            _ => &["base", "rhcsa", "wall", "heights"],
        };
        if self.done(self.summit().0) {
            return 0;
        }
        camps.iter().filter(|c| self.reached(c) < 1.0).map(|c| self.camp(c).1 - self.camp(c).0).sum()
    }
    /// With a date on the summit's exam: the day, and how many days each open step may take
    pub fn pace(&self, today: Day) -> Option<(Day, i64)> {
        let day = self.save.due.get(self.summit().2)?.day;
        let left = self.summit_left() as i64;
        (day >= today && left > 0).then(|| (day, ((day - today) / left).max(1)))
    }
    /// The skills where flash questions go wrong most
    pub fn weak(&self, bank: &crate::flash::Bank) -> Vec<String> {
        let mut by: BTreeMap<&str, u32> = BTreeMap::new();
        for c in bank.cards.iter() {
            if let Some(n) = self.save.flash_miss.get(&c.id) {
                *by.entry(c.area.as_str()).or_default() += n;
            }
        }
        let mut v: Vec<_> = by.into_iter().collect();
        v.sort_by_key(|a| std::cmp::Reverse(a.1));
        v.iter().take(3).filter_map(|a| self.trail.step(a.0).map(|s| s.title.clone())).collect()
    }

    // ---- doing

    /// A finished flash round. `points` is what it scored; the XP stops at the day's cap.
    #[allow(clippy::too_many_arguments)]
    pub fn flash_done(&mut self, right: u32, asked: u32, combo: u32, points: u32, wrong: &[String], fixed: &[String], today: Day) -> Vec<News> {
        for id in wrong {
            *self.save.flash_miss.entry(id.clone()).or_default() += 1;
        }
        for id in fixed {
            if let Some(n) = self.save.flash_miss.get_mut(id) {
                *n -= 1;
                if *n == 0 {
                    self.save.flash_miss.remove(id);
                }
            }
        }
        if asked == 0 {
            return vec![];
        }
        let had: u32 = self.save.log.iter().filter(|e| e.day == today && e.what == What::Flash).map(|e| e.xp).sum();
        let xp = points.min(FLASH_CAP.saturating_sub(had));
        self.note(today, What::Flash, &format!("{right}/{asked}/{combo}"), format!("Flash round: {right} of {asked}"), xp, 1);
        let record = points > self.save.flash_best && self.save.flash_best > 0;
        self.save.flash_best = self.save.flash_best.max(points);
        let mut n = self.settle(today, xp);
        if record {
            n.insert(0, News { title: "New flash record!".into(), text: format!("{points} points, {right} right, best combo {combo}."), big: true });
        }
        n
    }

    pub fn own_add(&mut self, title: &str, xp: u32) {
        let title: String = title.trim().chars().take(120).collect();
        if !title.is_empty() {
            self.save.own.push(Own { id: self.save.own_next, title, xp: xp.clamp(10, 500), done: None });
            self.save.own_next += 1;
        }
    }
    pub fn own_done(&mut self, id: u64, today: Day) -> Vec<News> {
        let Some(o) = self.save.own.iter_mut().find(|o| o.id == id && o.done.is_none()) else { return vec![] };
        o.done = Some(today);
        let (title, xp) = (o.title.clone(), o.xp);
        self.note(today, What::Own, &id.to_string(), title.clone(), xp, 0);
        let mut n = self.settle(today, xp);
        n.insert(0, News { title: format!("+{xp} XP: {title}"), text: String::new(), big: false });
        n
    }
    /// Removes it, with its XP if it was done.
    pub fn own_drop(&mut self, id: u64) {
        self.save.own.retain(|o| o.id != id);
        self.save.log.retain(|e| !(e.what == What::Own && e.id == id.to_string()));
    }

    fn note(&mut self, day: Day, what: What, id: &str, text: String, xp: u32, mins: i64) {
        self.save.log.push(Entry { day, what, id: id.into(), text, xp, mins });
    }

    pub fn finish(&mut self, id: &str, day: Day, today: Day) -> Vec<News> {
        let Some(s) = self.trail.step(id).cloned() else { return vec![] };
        if self.done(id) {
            return vec![];
        }
        self.save.done.insert(id.into(), day.min(today));
        self.note(day.min(today), What::Step, id, s.title.clone(), s.xp, 0);
        let mut n = self.settle(today, s.xp);
        if s.kind == Kind::Exam {
            n.insert(0, News { title: "You passed!".into(), text: format!("{}\n\n+{} XP", s.title.trim_start_matches("Pass "), s.xp), big: true });
        } else {
            n.insert(0, News { title: format!("+{} XP: {}", s.xp, s.title), text: String::new(), big: false });
        }
        n
    }

    /// Takes a step back, with its XP and any title that needed it.
    pub fn undo(&mut self, id: &str) {
        self.save.done.remove(id);
        self.save.log.retain(|e| !(e.what == What::Step && e.id == id));
        for t in self.trail.titles.clone() {
            if self.done(&t.id) && !self.title_earned(&t.id) {
                self.save.done.remove(&t.id);
                self.save.log.retain(|e| !(e.what == What::Title && e.id == t.id));
            }
        }
    }

    /// Sat an exam and didn't pass. That takes nerve, so it pays, twice per exam at most.
    pub fn tried(&mut self, id: &str, day: Day, today: Day) -> Vec<News> {
        let Some(title) = self.trail.step(id).map(|s| s.title.clone()) else { return vec![] };
        let before = self.save.log.iter().filter(|e| e.what == What::Tried && e.id == id).count();
        let xp = if before < 2 { 300 } else { 0 };
        self.note(day.min(today), What::Tried, id, format!("Sat the exam: {}", title.trim_start_matches("Pass ")), xp, 0);
        self.save.due.remove(id);
        let mut n = self.settle(today, xp);
        n.insert(
            0,
            News {
                title: format!("You showed up. +{xp} XP"),
                text: "Now you know what it asks. Write down what surprised you while it's fresh, then pick the next date.".into(),
                big: true,
            },
        );
        n
    }

    pub fn study(&mut self, mins: i64, about: &str, today: Day) -> Vec<News> {
        let mins = mins.clamp(1, 24 * 60);
        let had: i64 = self.save.log.iter().filter(|e| e.day == today && e.what == What::Study).map(|e| e.mins).sum();
        let xp = (STUDY_CAP - had).clamp(0, mins) as u32;
        let text = if about.trim().is_empty() { "Studied".to_string() } else { about.trim().chars().take(120).collect() };
        self.note(today, What::Study, "", text, xp, mins);
        let mut n = self.settle(today, xp);
        n.insert(0, News { title: format!("+{xp} XP for {}", hours(mins)), text: String::new(), big: false });
        n
    }

    /// Which drills a boss brings this time
    pub fn boss_drills(&self, boss: &str, seed: u64) -> Vec<String> {
        let Some(b) = self.trail.boss(boss) else { return vec![] };
        let mut pool: Vec<String> =
            if b.from.iter().any(|f| f == "*") { self.drills.drills.iter().map(|d| d.id.clone()).collect() } else { b.from.clone() };
        let mut got = b.must.clone();
        pool.retain(|p| !got.contains(p));
        let mut dice = Dice(seed);
        while got.len() < b.count && !pool.is_empty() {
            got.push(pool.swap_remove(dice.roll(pool.len())));
        }
        got
    }

    pub fn drill_passed(&mut self, id: &str, mins: i64, today: Day) -> Vec<News> {
        let Some(d) = self.drills.get(id).cloned() else { return vec![] };
        let xp = if self.passes(id) == 0 {
            d.xp
        } else if self.save.log.iter().any(|e| e.what == What::Drill && e.id == id && e.day == today) {
            0
        } else {
            d.xp / 4
        };
        self.note(today, What::Drill, id, format!("Drill: {}", d.title), xp, mins.clamp(1, d.minutes * 3));
        self.save.active = None;
        let mut n = self.settle(today, xp);
        n.insert(0, News { title: format!("Checked and passed: {}. +{xp} XP", d.title), text: String::new(), big: false });
        n
    }

    /// Hands in a boss fight: how many drills passed. The time still counts when it's lost.
    pub fn boss_done(&mut self, right: usize, of: usize, mins: i64, today: Day) -> Vec<News> {
        let Some(id) = self.save.active.take().and_then(|a| a.boss) else { return vec![] };
        let Some(b) = self.trail.boss(&id).cloned() else { return vec![] };
        let mins = mins.clamp(1, b.minutes);
        let percent = right * 100 / of.max(1);
        if percent < b.pass {
            self.note(today, What::Study, "", format!("Fought {}: {right} of {of}", b.name), 50, mins);
            let mut n = self.settle(today, 50);
            n.insert(
                0,
                News {
                    title: format!("{} still stands", b.name),
                    text: format!(
                        "{right} of {of} drills passed. You need {}%.\n\nThe ones you missed are your study list. +50 XP for the fight.",
                        b.pass
                    ),
                    big: true,
                },
            );
            return n;
        }
        let xp = if self.beaten(&id) { b.xp / 5 } else { b.xp };
        self.note(today, What::Boss, &id, format!("Beat {}: {right} of {of}", b.name), xp, mins);
        let mut n = self.settle(today, xp);
        n.insert(
            0,
            News {
                title: format!("{} is down!", b.name),
                text: format!("{right} of {of} drills passed, with {} to spare.\n\n+{xp} XP", hours(b.minutes - mins)),
                big: true,
            },
        );
        n
    }

    fn title_earned(&self, id: &str) -> bool {
        self.trail.title(id).is_some_and(|t| t.all.iter().all(|e| self.done(e)) && t.any.iter().filter(|e| self.done(e)).count() >= t.count)
    }

    /// Everything that follows by itself from what just happened.
    /// `gained` is the XP that was just added, to notice a new rank.
    pub fn settle(&mut self, today: Day, gained: u32) -> Vec<News> {
        let before = RANKS.iter().rposition(|r| self.xp().saturating_sub(gained) >= r.0).unwrap_or(0);
        let mut news = vec![];
        for t in self.trail.titles.clone() {
            if !self.done(&t.id) && self.title_earned(&t.id) {
                self.save.done.insert(t.id.clone(), today);
                self.note(today, What::Title, &t.id, t.name.clone(), t.xp, 0);
                news.push(News {
                    title: t.name.clone(),
                    text: format!("Red Hat awards this one by itself, once the exams are there.\n\n+{} XP", t.xp),
                    big: true,
                });
            }
        }
        let w = days::week(today);
        let key = w.to_string();
        if !self.save.off.contains(&w) && self.week_minutes(w) >= self.goal(w) && !self.save.log.iter().any(|e| e.what == What::Week && e.id == key) {
            let s = self.streak(today).weeks;
            let xp = 100 + 25 * s.min(8);
            self.note(today, What::Week, &key, "Weekly goal reached".into(), xp, 0);
            news.push(News { title: format!("Weekly goal reached. +{xp} XP, streak {s}"), text: String::new(), big: false });
        }
        let quests = self.quests(today);
        for q in quests.iter().filter(|q| q.done) {
            if !self.save.log.iter().any(|e| e.day == today && e.what == What::Quest && e.id == q.id) {
                self.note(today, What::Quest, q.id, format!("Quest: {}", q.text), QUEST_XP, 0);
                news.push(News { title: format!("Quest done. +{QUEST_XP} XP"), text: String::new(), big: false });
            }
        }
        if quests.len() == 3 && quests.iter().all(|q| q.done) && self.cache_found(today).is_none() {
            // How much is in it changes from day to day, and is only known once it's open.
            let xp = 50 + Dice((today as u64).wrapping_mul(31).wrapping_add(7)).roll(151) as u32;
            self.note(today, What::Cache, &today.to_string(), "Summit cache".into(), xp, 0);
            news.push(News {
                title: "Summit cache found!".into(),
                text: format!("All three of today's quests are done.\n\nInside: +{xp} XP"),
                big: true,
            });
        }
        let s = self.streak(today);
        for b in &BADGES {
            if !self.save.badges.contains_key(b.id) && (b.test)(self, &s) {
                self.save.badges.insert(b.id.into(), today);
                news.push(News { title: format!("Badge: {}", b.name), text: String::new(), big: false });
            }
        }
        let won: Vec<usize> =
            self.save.rewards.iter().enumerate().filter(|(_, r)| r.earned.is_none() && self.goal_met(&r.goal, s.best)).map(|(i, _)| i).collect();
        for i in won {
            self.save.rewards[i].earned = Some(today);
            news.push(News {
                title: format!("You earned it: {}", self.save.rewards[i].name),
                text: "You promised yourself this. Go and get it.".into(),
                big: true,
            });
        }
        let (n, name, ..) = self.rank();
        if n - 1 > before {
            news.push(News { title: format!("New rank: {name}"), text: format!("Rank {n} of {}", RANKS.len()), big: true });
        }
        news
    }
}
