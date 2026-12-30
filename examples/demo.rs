// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Dennis Walter Godowsky
//! Prints an invented save, for screenshots: cargo run --example demo -- DAY > climb.json
use phosphor_climb::game::*;

fn main() {
    let today: i64 = std::env::args().nth(1).unwrap().parse().unwrap();
    let mut g = Game::new(Save::default());
    for (n, id) in
        ["rh024", "lfs101-start", "lfs101-half", "vm", "snapshot", "lfs101-done", "book", "o-tools", "o-users", "o-scripts"].iter().enumerate()
    {
        let d = today - 45 + 4 * n as i64;
        g.finish(id, d, d);
        g.study(130, "LFS101", d + 1);
    }
    ["grep", "archive", "links", "users", "script"].iter().for_each(|d| drop(g.drill_passed(d, 8, today - 6)));
    g.study(80, "Storage chapter", today);
    g.save.active = Some(Active { boss: Some("foothill".into()), drills: vec![], seed: 1, started: 0, boot: String::new(), machine: String::new() });
    g.boss_done(4, 4, 41, today - 5);
    let r = |n: &str, goal| Reward { name: n.into(), goal, earned: None, taken: None };
    g.save.rewards = vec![
        r("Movie night", Goal::Boss("foothill".into())),
        r("New lens", Goal::Step("ex200".into())),
        r("Weekend away", Goal::Title("rhce-el".into())),
    ];
    g.settle(today, 0);
    g.save.due.insert("ex200".into(), Due { day: today + 74, in_date: true });
    g.save.due.insert("book-done".into(), Due { day: today + 40, in_date: false });
    g.save.vm = "practice".into();
    println!("{}", serde_json::to_string_pretty(&g.save).unwrap());
}
