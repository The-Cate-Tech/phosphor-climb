// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Dennis Walter Godowsky
use phosphor_climb::{date_link, days, drills, game::*, selftest, store, trail::Kind};

/// XP without the day's quests, which stay earned when a step is taken back
fn core_xp(g: &Game) -> u32 {
    g.save.log.iter().filter(|e| !matches!(e.what, What::Quest | What::Cache)).map(|e| e.xp).sum()
}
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
    let empty = core_xp(&g);
    g.finish("ex200", MON, MON);
    let n = g.finish("ex342", MON, MON);
    assert!(n.iter().any(|n| n.title == "RHCE in Enterprise Linux" && n.big));
    assert!(!g.done("rhca-el"));
    ["ex415", "ex362", "ex442"].iter().for_each(|e| drop(g.finish(e, MON, MON)));
    assert!(g.done("rhca-el") && !g.done("rhca-ansible"));
    g.undo("ex342");
    assert!(!g.done("rhce-el") && !g.done("rhca-el") && g.done("ex200"));
    ["ex200", "ex415", "ex362", "ex442"].iter().for_each(|e| g.undo(e));
    assert_eq!(core_xp(&g), empty, "taking everything back leaves no XP behind");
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
    assert_eq!(selftest::run().unwrap().len(), 5);
}

// ---- 0.2.0

#[test]
fn the_flash_bank_holds_together() {
    let g = game();
    let bank = phosphor_climb::flash::Bank::load();
    assert!(bank.cards.len() >= 100);
    let mut ids = BTreeSet::new();
    for c in &bank.cards {
        assert!(ids.insert(&c.id), "{} twice", c.id);
        assert_eq!(c.a.iter().collect::<BTreeSet<_>>().len(), 4, "{}", c.id);
        assert_eq!(g.trail.step(&c.area).map(|s| s.kind), Some(Kind::Skill), "{}", c.area);
        assert!(!c.why.is_empty() && c.q.len() < 120 && c.a.iter().all(|a| a.len() < 70), "{}", c.id);
    }
    // Every skill area has questions.
    let areas: BTreeSet<_> = bank.cards.iter().map(|c| c.area.as_str()).collect();
    assert_eq!(areas.len(), 10);
    for seed in 0..50 {
        let deck = bank.deck(&g.save.flash_miss, seed);
        assert_eq!(deck.iter().collect::<BTreeSet<_>>().len(), bank.cards.len());
        let (mixed, right) = bank.mixed(deck[0], seed);
        assert_eq!(mixed[right], bank.cards[deck[0]].a[0]);
        assert_eq!(mixed.iter().collect::<BTreeSet<_>>().len(), 4);
    }
    // The right answer isn't always in the same place.
    let spots: BTreeSet<_> = (0..40).map(|s| bank.mixed(3, s).1).collect();
    assert_eq!(spots.len(), 4);
    // Missed cards come early.
    let miss: std::collections::BTreeMap<String, u32> = [(bank.cards[70].id.clone(), 4)].into();
    let early = (0..200).filter(|s| bank.deck(&miss, *s).iter().position(|c| *c == 70).unwrap() < 20).count();
    assert!(early > 120, "{early}");
}

#[test]
fn flash_rounds_pay_up_to_the_cap() {
    use phosphor_climb::flash::multiplier;
    assert_eq!([0, 2, 3, 5, 6, 40].map(multiplier), [1, 1, 2, 2, 3, 3]);
    let mut g = game();
    let flash = |g: &Game| g.save.log.iter().filter(|e| e.what == What::Flash).map(|e| e.xp).sum::<u32>();
    assert!(g.flash_done(0, 0, 0, 0, &[], &[], MON).is_empty() && g.save.log.is_empty());
    g.flash_done(9, 10, 6, 150, &["tools-1".into()], &[], MON);
    assert_eq!((flash(&g), g.save.flash_best, g.save.flash_miss["tools-1"]), (150, 150, 1));
    let n = g.flash_done(12, 12, 12, 300, &[], &["tools-1".into()], MON);
    assert_eq!(flash(&g), FLASH_CAP);
    assert!(n.iter().any(|n| n.title == "New flash record!") && g.save.flash_miss.is_empty());
    g.flash_done(5, 5, 5, 70, &[], &[], MON);
    assert_eq!(flash(&g), FLASH_CAP, "nothing more today");
    g.flash_done(5, 5, 5, 70, &[], &[], MON + 1);
    assert_eq!(flash(&g), FLASH_CAP + 70, "tomorrow pays again");
    assert!(g.save.badges.contains_key("quick") && g.save.badges.contains_key("roll"));
}

#[test]
fn three_quests_a_day_and_a_cache() {
    let mut g = game();
    let q = g.quests(MON);
    assert_eq!(q.len(), 3);
    assert_eq!(q.iter().map(|q| q.id).collect::<Vec<_>>(), g.quests(MON).iter().map(|q| q.id).collect::<Vec<_>>(), "the same all day");
    assert!(!q.iter().any(|q| q.done || q.id == "drill"), "no drill quest without a VM");
    let sets: BTreeSet<Vec<&str>> = (0..30).map(|d| g.quests(MON + d).iter().map(|q| q.id).collect()).collect();
    assert!(sets.len() > 5, "the quests change from day to day");
    // Do whatever today asks for.
    g.study(30, "", MON);
    g.flash_done(9, 10, 6, 150, &[], &[], MON);
    g.flash_done(9, 10, 6, 150, &[], &[], MON);
    let n = g.finish("rh024", MON, MON);
    assert!(g.quests(MON).iter().all(|q| q.done));
    assert!(n.iter().any(|n| n.title == "Summit cache found!" && n.big) || g.cache_found(MON).is_some());
    let cache = g.cache_found(MON).unwrap();
    assert!((50..=200).contains(&cache));
    let paid = |g: &Game| g.save.log.iter().filter(|e| matches!(e.what, What::Quest | What::Cache)).map(|e| e.xp).sum::<u32>();
    assert_eq!(paid(&g), 3 * QUEST_XP + cache);
    g.study(30, "", MON);
    g.finish("vm", MON, MON);
    assert_eq!(paid(&g), 3 * QUEST_XP + cache, "once a day");
    assert!(g.save.badges.contains_key("cache"));
    assert!(!g.quests(MON + 1).iter().any(|q| q.done), "a new day starts empty");
}

#[test]
fn your_summit_sets_the_count_and_the_pace() {
    let mut g = game();
    let all = |g: &Game, c: &str| g.camp(c).1;
    assert_eq!((g.summit().1, g.summit_left()), ("RHCSA", all(&g, "base") + all(&g, "rhcsa")));
    assert_eq!(g.pace(MON), None);
    g.save.due.insert("ex200".into(), Due { day: MON + 100, in_date: false });
    assert_eq!(g.pace(MON), Some((MON + 100, 5)));
    g.finish("rh024", MON, MON);
    assert_eq!(g.summit_left(), 19);
    g.save.summit = "rhce-el".into();
    assert_eq!(g.summit_left(), 19 + all(&g, "wall"));
    assert_eq!(g.pace(MON), None, "the pace follows the summit's own exam");
    g.finish("ex200", MON, MON);
    assert_eq!(g.summit_left(), all(&g, "wall"));
    g.save.summit = "ex200".into();
    assert_eq!(g.summit_left(), 0);
    g.save.summit = "nonsense".into();
    assert_eq!(g.summit().1, "RHCSA");
}

#[test]
fn steps_of_your_own() {
    let mut g = game();
    g.own_add("   ", 100);
    g.own_add("Fix the NAS share", 100);
    g.own_add("Too much", 99_999);
    assert_eq!(g.save.own.iter().map(|o| o.xp).collect::<Vec<_>>(), [100, 500]);
    let id = g.save.own[0].id;
    g.own_done(id, MON);
    assert!(g.own_done(id, MON).is_empty(), "once");
    let own = |g: &Game| g.save.log.iter().filter(|e| e.what == What::Own).map(|e| e.xp).sum::<u32>();
    assert_eq!(own(&g), 100);
    g.own_drop(id);
    assert_eq!((own(&g), g.save.own.len()), (0, 1));
}

#[test]
fn packs_add_camps_and_bad_ones_are_named() {
    let dir = std::env::temp_dir().join(format!("climb-packs-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("aws.json"), r#"{"name": "AWS", "about": "Cloud", "steps": [{"title": "Cloud Practitioner", "xp": 700, "kind": "exam", "url": "https://aws.amazon.com/certification/"}, {"title": "Read the docs", "xp": 999999, "url": "http://plain.example"}]}"#).unwrap();
    std::fs::write(dir.join("broken.json"), "{ nope").unwrap();
    std::fs::write(dir.join("extra.json"), r#"{"name": "X", "steps": [{"title": "t", "xp": 1}], "run": "rm -rf"}"#).unwrap();
    std::fs::write(dir.join("notes.txt"), "not a pack").unwrap();
    let (mut g, trouble) = Game::open(Save::default(), &dir);
    assert_eq!(trouble.len(), 2);
    assert!(trouble[0].starts_with("broken.json") && trouble[1].starts_with("extra.json"));
    let s = g.trail.step("pack-aws-2").unwrap();
    assert_eq!((s.xp, s.url.as_ref(), s.kind), (5000, None, Kind::Do), "capped, and only https links");
    g.finish("pack-aws-1", MON, MON);
    assert!(g.done("pack-aws-1") && !g.save.badges.contains_key("other") && g.renewals().is_empty());
    let (g2, t2) = Game::open(Save::default(), &dir.join("not-there"));
    assert!(t2.is_empty() && g2.trail.step("pack-aws-1").is_none());
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn an_old_save_opens() {
    let old = r#"{"version": 1, "log": [{"day": 20822, "what": "step", "id": "rh024", "text": "x", "xp": 100}], "done": {"rh024": 20822}, "vm": "practice", "look": "dark"}"#;
    let s: Save = serde_json::from_str(old).unwrap();
    assert_eq!((s.summit.as_str(), s.coach.on, s.coach.url.as_str(), s.own.len()), ("ex200", false, "http://127.0.0.1:8080", 0));
    assert_eq!(Game::new(s).xp(), 100);
}

#[test]
fn the_coach_only_talks_to_this_pc() {
    use phosphor_climb::coach::endpoint;
    for good in ["http://127.0.0.1:8080", "http://localhost:1234/", " http://[::1]:9000/v1 "] {
        assert!(endpoint(good).unwrap().ip().is_loopback(), "{good}");
    }
    for bad in [
        "https://127.0.0.1:8080",
        "http://192.168.1.5:8080",
        "http://example.com:80",
        "http://127.0.0.1",
        "http://127.0.0.1.evil.com:80",
        "http://localhost@evil.com:80",
        "127.0.0.1:8080",
        "http://0.0.0.0:8080",
        "",
    ] {
        assert!(endpoint(bad).is_err(), "{bad}");
    }
}

#[test]
fn the_coach_gets_facts_not_guesses() {
    let mut g = game();
    g.finish("rh024", MON, MON);
    g.save.due.insert("ex200".into(), Due { day: MON + 60, in_date: true });
    g.flash_done(3, 6, 2, 30, &["security-5".into(), "security-6".into()], &[], MON);
    let f = phosphor_climb::coach::facts(&g, MON);
    for part in ["2027-01-04", "Valley Walker", "RHCSA", "2027-03-05", "Manage security", "Enroll in LFS101", "Today's quests"] {
        assert!(f.contains(part), "{part}\n{f}");
    }
    assert!(phosphor_climb::coach::system(&g, MON).contains("never seen a real exam"));
}

/// The whole conversation with a stand-in for llama-server: streamed in chunks, plain, and refusing.
#[test]
fn talking_to_a_model_server() {
    use phosphor_climb::coach::{chat, ready, Stop};
    use std::io::{BufRead, BufReader, Read, Write};
    let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}", l.local_addr().unwrap());
    let t = std::thread::spawn(move || {
        let mut bodies = vec![];
        for n in 0..4 {
            let (mut c, _) = l.accept().unwrap();
            let mut r = BufReader::new(c.try_clone().unwrap());
            let (mut line, mut len) = (String::new(), 0);
            loop {
                line.clear();
                r.read_line(&mut line).unwrap();
                if let Some(v) = line.to_ascii_lowercase().strip_prefix("content-length:") {
                    len = v.trim().parse().unwrap();
                }
                if line.trim().is_empty() {
                    break;
                }
            }
            let mut body = vec![0; len];
            r.read_exact(&mut body).unwrap();
            bodies.push(String::from_utf8(body).unwrap());
            let chunk = |s: &str| format!("{:x}\r\n{s}\r\n", s.len());
            let answer = match n {
                0 => "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: 2\r\n\r\n{}".to_string(),
                1 => {
                    let ev = |t: &str| format!("data: {{\"choices\":[{{\"delta\":{{\"content\":\"{t}\"}}}}]}}\n\n");
                    // One event split across two chunks, as a server is allowed to.
                    let (a, b) = (ev("Keep "), ev("climbing."));
                    format!(
                        "HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nTransfer-Encoding: chunked\r\n\r\n{}{}{}{}{}0\r\n\r\n",
                        chunk(": hello\n\n"),
                        chunk(&a[..9]),
                        chunk(&a[9..]),
                        chunk(&b),
                        chunk("data: [DONE]\n\n")
                    )
                }
                2 => {
                    let b = r#"{"choices":[{"message":{"content":"All at once."}}]}"#;
                    format!("HTTP/1.1 200 OK\r\nContent-Length: {}\r\n\r\n{b}", b.len())
                }
                _ => {
                    let b = r#"{"error":{"message":"model not loaded"}}"#;
                    format!("HTTP/1.1 400 Bad Request\r\nContent-Length: {}\r\n\r\n{b}", b.len())
                }
            };
            c.write_all(answer.as_bytes()).unwrap();
        }
        bodies
    });
    assert_eq!(ready(&url), Ok(()));
    let said = vec![("user".to_string(), "How am I doing?".to_string())];
    let mut got = String::new();
    assert_eq!(chat(&url, "SYSTEM", &said, &Stop::default(), |p| got.push_str(p)), Ok(()));
    assert_eq!(got, "Keep climbing.");
    got.clear();
    chat(&url, "SYSTEM", &said, &Stop::default(), |p| got.push_str(p)).unwrap();
    assert_eq!(got, "All at once.");
    assert_eq!(chat(&url, "SYSTEM", &said, &Stop::default(), |_| {}).unwrap_err(), "The model server said: model not loaded");
    let bodies = t.join().unwrap();
    let sent: serde_json::Value = serde_json::from_str(&bodies[1]).unwrap();
    assert_eq!(
        (sent["messages"][0]["content"].as_str(), sent["messages"][1]["role"].as_str(), sent["stream"].as_bool()),
        (Some("SYSTEM"), Some("user"), Some(true))
    );
    assert!(chat(&url, "S", &said, &Stop::default(), |_| {}).unwrap_err().contains("isn't answering"), "nobody there any more");
}

#[test]
fn update_answers_are_read_right() {
    use phosphor_climb::update::{read, Update};
    assert_eq!(read(Some(0), "", ""), Update::Newest);
    assert_eq!(read(Some(100), "\nphosphor-climb.x86_64    0.3.0-1.el10    phosphor\n", ""), Update::Ready("0.3.0-1.el10".into()));
    assert_eq!(read(Some(1), "", "Error: No such repo\n"), Update::Trouble("Error: No such repo".into()));
}

#[test]
fn the_connector_is_off_until_switched_on() {
    let dir = std::env::temp_dir().join(format!("climb-link-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::env::set_var("XDG_DATA_HOME", &dir);
    let off = phosphor_climb::link::call("status", MON);
    assert_eq!(off["ok"], false);
    assert!(phosphor_climb::link::switch(true).is_err() || unsafe { libc::isatty(0) } == 1, "needs a keyboard");
    std::fs::create_dir_all(dir.join("phosphor-climb")).unwrap();
    std::fs::write(dir.join("phosphor-climb/link"), "on\n").unwrap();
    let on = phosphor_climb::link::call("status", MON);
    assert!(on["result"]["facts"].as_str().unwrap().contains("Valley Walker"));
    assert_eq!(phosphor_climb::link::call("trail", MON)["result"]["camps"][0]["camp"], "Base Camp");
    assert_eq!(phosphor_climb::link::call("delete_everything", MON)["ok"], false);
    assert_eq!(phosphor_climb::link::schema().as_array().unwrap().len(), 2);
    phosphor_climb::link::switch(false).unwrap();
    assert_eq!(phosphor_climb::link::call("status", MON)["ok"], false);
    std::env::remove_var("XDG_DATA_HOME");
    std::fs::remove_dir_all(dir).unwrap();
}
