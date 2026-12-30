// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Dennis Walter Godowsky
use phosphor_climb::{date_link, days, drills, game::*, selftest, store, trail::Kind};
use std::collections::BTreeSet;

const MON: i64 = 20822; // Monday 4 January 2027

fn game() -> Game {
    Game::new(Save::default())
}

#[test]
fn days_are_right() {
    assert_eq!(days::iso(0), "1970-01-01");
    assert_eq!(days::parse_iso("2027-01-04"), Some(MON));
    assert_eq!(days::parse_iso("2027-02-29"), None);
    assert_eq!(days::parse_iso("2027-13-01"), None);
    assert_eq!(days::us(MON), "01/04/2027");
    assert_eq!(days::week(MON), days::week(MON + 6));
    assert_eq!(days::week(MON) - 1, days::week(MON - 1));
    assert_eq!(days::week_start(days::week(MON + 3)), MON);
    for d in -800_000..800_000 {
        let (y, m, dd) = days::to_ymd(d);
        assert_eq!(days::from_ymd(y, m, dd), d);
    }
    assert_eq!(days::iso(days::three_years(days::from_ymd(2028, 2, 29))), "2031-03-01");
}

#[test]
fn the_trail_holds_together() {
    let g = game();
    let mut seen = BTreeSet::new();
    for s in g.trail.steps() {
        assert!(seen.insert(s.id.clone()), "{} is there twice", s.id);
        assert!(s.xp > 0);
        assert!(s.url.iter().all(|u| u.starts_with("https://")));
        s.drills.iter().for_each(|d| assert!(g.drills.get(d).is_some(), "{d}"));
    }
    for t in &g.trail.titles {
        assert!(!seen.contains(&t.id) && t.any.len() >= t.count);
        t.all.iter().chain(&t.any).for_each(|e| assert_eq!(g.trail.step(e).map(|s| s.kind), Some(Kind::Exam), "{e}"));
    }
    for b in &g.trail.bosses {
        b.must.iter().chain(b.from.iter().filter(|f| *f != "*")).for_each(|d| assert!(g.drills.get(d).is_some(), "{d}"));
        for seed in 0..200 {
            let got = g.boss_drills(&b.id, seed);
            assert_eq!(got.len(), b.count);
            assert_eq!(got.iter().collect::<BTreeSet<_>>().len(), b.count);
        }
    }
    // Every drill belongs to an objective.
    let used: BTreeSet<_> = g.trail.steps().flat_map(|s| s.drills.clone()).collect();
    assert_eq!(used.len(), g.drills.drills.len());
}

#[test]
fn no_blank_is_left_in_a_drill() {
    let g = game();
    let blank = |s: &str| {
        s.match_indices('{').any(|(i, _)| {
            let inside: String = s[i + 1..].chars().take_while(|c| *c != '}').collect();
            !inside.is_empty() && inside.chars().all(|c| c.is_ascii_lowercase() || c == '2') && !s[..i].ends_with('$') && inside.len() > 2
        })
    };
    for d in &g.drills.drills {
        for seed in 0..60 {
            let d = g.drills.deal(&d.id, seed).unwrap();
            for t in d.task.iter().chain(d.checks.iter().flat_map(|c| [&c.0, &c.1])) {
                assert!(!blank(t), "{}: {t}", d.id);
            }
        }
        assert_eq!(g.drills.deal(&d.id, 5).unwrap().task, g.drills.deal(&d.id, 5).unwrap().task);
    }
    let all: BTreeSet<_> = (0..40).map(|s| g.drills.deal("users", s).unwrap().task).collect();
    assert!(all.len() > 20, "drills should differ from try to try");
}

#[test]
fn steps_titles_and_taking_back() {
    let mut g = game();
    assert_eq!(g.next().unwrap().id, "rh024");
    g.finish("rh024", MON, MON);
    let xp = g.xp();
    assert!(g.finish("rh024", MON, MON).is_empty());
    assert_eq!(g.xp(), xp, "a step pays once");
    let empty = g.xp();
    g.finish("ex200", MON, MON);
    let n = g.finish("ex342", MON, MON);
    assert!(n.iter().any(|n| n.title == "RHCE in Enterprise Linux" && n.big));
    assert!(!g.done("rhca-el"));
    ["ex415", "ex362", "ex442"].iter().for_each(|e| drop(g.finish(e, MON, MON)));
    assert!(g.done("rhca-el") && !g.done("rhca-ansible"));
    g.undo("ex342");
    assert!(!g.done("rhce-el") && !g.done("rhca-el") && g.done("ex200"));
    ["ex200", "ex415", "ex362", "ex442"].iter().for_each(|e| g.undo(e));
    assert_eq!(g.xp(), empty, "taking everything back leaves no XP behind");
}

#[test]
fn an_exam_settles_the_study_before_it() {
    let mut g = game();
    g.finish("ex200", MON, MON);
    assert_eq!((g.reached("base"), g.reached("rhcsa"), g.reached("wall")), (1.0, 1.0, 0.0));
    assert_eq!(g.next().unwrap().id, "rh342");
    ["ex342", "ex415", "ex362", "ex442"].iter().for_each(|e| drop(g.finish(e, MON, MON)));
    assert!(g.next().is_none() && g.done("rhca-el"));
}

#[test]
fn a_date_in_the_future_becomes_today() {
    let mut g = game();
    g.finish("ex200", MON + 50, MON);
    assert_eq!(g.save.done["ex200"], MON);
    assert_eq!(g.renewals()[0].0, days::from_ymd(2030, 1, 4));
}

#[test]
fn studying_pays_up_to_the_cap() {
    let mut g = game();
    g.study(100, "", MON);
    g.study(200, "chapter 3", MON);
    let study: u32 = g.save.log.iter().filter(|e| e.what == What::Study).map(|e| e.xp).sum();
    assert_eq!(study, 180);
    assert_eq!(g.week_minutes(days::week(MON)), 300);
}

#[test]
fn streaks_forgive() {
    let mut g = game();
    let w = |n: i64| MON + 7 * n;
    (0..2).for_each(|n| drop(g.study(180, "", w(n))));
    assert_eq!(g.streak(w(1)).weeks, 2);
    // Week 2 in progress, nothing done yet: not lost.
    assert_eq!(g.streak(w(2)), Streak { weeks: 2, best: 2, rest: 1 });
    // Week 2 missed: the rest week pays for it.
    assert_eq!(g.streak(w(3)), Streak { weeks: 2, best: 2, rest: 0 });
    // Week 3 missed too: gone, but the best stays.
    assert_eq!(g.streak(w(4)), Streak { weeks: 0, best: 2, rest: 0 });
    // Unless it was marked off.
    g.save.off.insert(days::week(w(3)));
    assert_eq!(g.streak(w(4)).weeks, 2);
    // Four good weeks earn a rest week back.
    let mut g = game();
    (0..4).for_each(|n| drop(g.study(180, "", w(n))));
    assert_eq!(g.streak(w(3)).rest, 2);
    assert!(g.save.badges.contains_key("month"));
}

#[test]
fn a_new_goal_doesnt_rewrite_the_past() {
    let mut g = game();
    g.study(180, "", MON);
    g.save.goals.insert(days::week(MON) + 1, 600);
    assert_eq!(g.goal(days::week(MON)), 180);
    assert_eq!(g.goal(days::week(MON) + 5), 600);
    assert_eq!(g.streak(MON + 7).weeks, 1);
}

#[test]
fn the_weekly_bonus_comes_once() {
    let mut g = game();
    g.study(180, "", MON);
    g.study(180, "", MON + 1);
    assert_eq!(g.save.log.iter().filter(|e| e.what == What::Week).count(), 1);
}

#[test]
fn drills_pay_less_the_second_time() {
    let mut g = game();
    let pay = |g: &mut Game, day| {
        g.drill_passed("lvm", 10, day);
        g.save.log.iter().rfind(|e| e.what == What::Drill).unwrap().xp
    };
    assert_eq!([pay(&mut g, MON), pay(&mut g, MON), pay(&mut g, MON + 1)], [200, 0, 50]);
}

#[test]
fn bosses_need_seventy_percent() {
    let mut g = game();
    let a = Active { boss: Some("foothill".into()), drills: vec![], seed: 1, started: 0, boot: "b".into(), machine: "m".into() };
    g.save.active = Some(a.clone());
    g.boss_done(2, 4, 30, MON);
    assert!(!g.beaten("foothill") && g.save.active.is_none());
    g.save.active = Some(a);
    let n = g.boss_done(3, 4, 30, MON);
    assert!(g.beaten("foothill") && n[0].title.contains("down"));
    assert!(g.save.badges.contains_key("boss"));
}

#[test]
fn trying_counts() {
    let mut g = game();
    g.save.due.insert("ex200".into(), Due { day: MON, in_date: true });
    (0..4).for_each(|n| drop(g.tried("ex200", MON + n, MON + n)));
    assert_eq!(g.xp(), 600);
    assert!(g.save.badges.contains_key("showed") && !g.save.badges.contains_key("fell"));
    assert!(g.dates().is_empty(), "a day that's over is gone");
    g.finish("ex200", MON + 9, MON + 9);
    assert!(g.save.badges.contains_key("fell"));
}

#[test]
fn own_rewards_are_earned_once_and_kept() {
    let mut g = game();
    for goal in [Goal::Step("ex200".into()), Goal::Xp(2000), Goal::Streak(1), Goal::Boss("rhcsa".into()), Goal::Title("rhce-el".into())] {
        assert!(!g.goal_text(&goal).is_empty());
        g.save.rewards.push(Reward { name: "lens".into(), goal, earned: None, taken: None });
    }
    let n = g.finish("ex200", MON, MON);
    assert_eq!(n.iter().filter(|n| n.title.contains("lens")).count(), 2);
    g.undo("ex200");
    assert_eq!(g.save.rewards[0].earned, Some(MON));
    assert!(!g.finish("ex200", MON, MON).iter().any(|n| n.title.contains("lens")));
}

#[test]
fn a_new_rank_is_noticed_once() {
    let mut g = game();
    assert!(g.finish("lfs101-done", MON, MON).iter().any(|n| n.title == "New rank: Trailhead"));
    assert!(!g.study(1, "", MON).iter().any(|n| n.title.starts_with("New rank")));
}

#[test]
fn only_plain_addresses() {
    for good in ["root@192.168.122.50", "practice", "me@vm.local:2222"] {
        assert!(drills::address(good).is_ok(), "{good}");
    }
    for bad in ["", "-oProxyCommand=x", "root@-oX", "a b", "root@vm;id", "x@y@z", "root@vm:0", "root@vm:99999", "fe80::1", "$(id)"] {
        assert!(drills::address(bad).is_err(), "{bad}");
    }
}

#[test]
fn half_an_answer_is_no_answer() {
    let g = game();
    let d = vec![g.drills.deal("tuned", 1).unwrap()];
    let full = "motd\nCLIMB machine a\nCLIMB boot b\nCLIMB os Rocky\nCLIMB spare 1\nCLIMB yes 0 0\nCLIMB yes 0 1\nCLIMB yes 0 2\nCLIMB end\n";
    let r = drills::read_report(full, &d).unwrap();
    assert!(r.drill_passed(0) && r.spare_disks == 1);
    assert!(!drills::read_report(&full.replace("yes 0 1", "no 0 1"), &d).unwrap().drill_passed(0));
    assert!(drills::read_report(&full.replace("CLIMB end\n", ""), &d).is_none());
    assert!(drills::read_report(&full.replace("CLIMB yes 0 1\n", ""), &d).is_none());
    assert!(drills::read_report(&full.replace("yes 0 1", "yes 9 9"), &d).is_none());
}

#[test]
fn a_damaged_file_is_set_aside() {
    let dir = std::env::temp_dir().join(format!("climb-test-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let f = dir.join("climb.json");
    assert_eq!(store::load(&f).unwrap(), (Save::default(), None));
    std::fs::write(&f, "{ not json").unwrap();
    let (s, told) = store::load(&f).unwrap();
    assert!(s == Save::default() && told.unwrap().contains("damaged-1"));
    assert_eq!(std::fs::read_to_string(dir.join("climb.damaged-1.json")).unwrap(), "{ not json");
    std::fs::write(&f, r#"{"version": 99}"#).unwrap();
    assert!(store::load(&f).is_err(), "a newer file is left alone");
    store::save(&f, &Save::default()).unwrap();
    use std::os::unix::fs::PermissionsExt;
    assert_eq!(std::fs::metadata(&f).unwrap().permissions().mode() & 0o777, 0o600);
    std::fs::remove_dir_all(dir).unwrap();
}

/// The words Date's bus expects, against a stand-in. scripts/test-date.sh uses the real one.
#[test]
fn talking_to_date() {
    use std::io::{BufRead, BufReader, Write};
    let dir = std::env::temp_dir().join(format!("climb-bus-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::env::set_var("XDG_RUNTIME_DIR", &dir);
    assert!(date_link::propose("x", MON, false).unwrap_err().contains("Allow suggestions"));
    let l = std::os::unix::net::UnixListener::bind(dir.join("phosphor-date.sock")).unwrap();
    let t = std::thread::spawn(move || {
        let mut asked = vec![];
        for answer in [
            r#"{"id":1,"ok":true,"result":{"saved":true}}"#,
            r#"{"id":1,"ok":false,"error":"another proposal is waiting for an answer"}"#,
            r#"{"id":1,"ok":true,"result":{"items":[{"title":"Climb: Finish LFS101","date":"2027-02-01"},{"title":"Dentist","date":"2027-02-02"}]}}"#,
        ] {
            let (mut c, _) = l.accept().unwrap();
            let mut s = String::new();
            BufReader::new(c.try_clone().unwrap()).read_line(&mut s).unwrap();
            asked.push(s);
            writeln!(c, "{answer}").unwrap();
        }
        asked
    });
    assert_eq!(date_link::propose("Finish LFS101", MON, false), Ok(true));
    assert!(date_link::propose("x", MON, true).unwrap_err().contains("waiting"));
    assert_eq!(date_link::events(), Ok(vec![("Finish LFS101".to_string(), days::from_ymd(2027, 2, 1))]));
    let asked = t.join().unwrap();
    assert!(asked[0].contains(r#""date":"2027-01-04""#) && asked[0].contains("propose_event"));
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn the_self_test_passes() {
    assert_eq!(selftest::run().unwrap().len(), 4);
}
