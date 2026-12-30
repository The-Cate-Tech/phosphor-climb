// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Dennis Walter Godowsky
//! For developers: proves every drill on a throwaway VM. A drill has to fail before its
//! solution (tests/solutions.json) runs, and pass after it.
//!   cargo run --example vmtest -- user@vm solve|check SEED [DRILL...]
use phosphor_climb::drills::{address, look, Drills};
use std::io::Write;
use std::process::{Command, Stdio};

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let (vm, how, seed) = (&a[0], a[1].as_str(), a[2].parse::<u64>().unwrap());
    let all = Drills::load();
    let sol: std::collections::BTreeMap<String, String> = serde_json::from_str(include_str!("../tests/solutions.json")).unwrap();
    let ids: Vec<String> = if a.len() > 3 { a[3..].to_vec() } else { all.drills.iter().map(|d| d.id.clone()).collect() };
    let dealt: Vec<_> = ids
        .iter()
        .map(|i| {
            // The solution goes through the same blanks as an extra line of the task.
            let mut d = all.clone();
            d.drills.iter_mut().find(|d| &d.id == i).unwrap().task.push(sol[i].clone());
            d.deal(i, seed).unwrap()
        })
        .collect();
    let mut bad = 0;
    let show = |want: bool, bad: &mut i32| {
        let r = look(vm, &dealt).unwrap_or_else(|e| panic!("{e}"));
        println!("{} | spare disks {} | boot {}", r.os, r.spare_disks, &r.boot[..8]);
        for (n, d) in dealt.iter().enumerate() {
            if r.drill_passed(n) != want {
                *bad += 1;
                println!("  WRONG {} (expected {want})", d.id);
                d.checks.iter().zip(&r.passed[n]).for_each(|(c, p)| println!("     {p} {} :: {}", c.0, c.1));
            }
        }
    };
    if how == "solve" {
        show(false, &mut bad);
        for d in &dealt {
            let (h, _) = address(vm).unwrap();
            let mut c = Command::new("ssh")
                .args(["-o", "BatchMode=yes", &h, "sudo bash -s"])
                .stdin(Stdio::piped())
                .stdout(Stdio::null())
                .stderr(Stdio::piped())
                .spawn()
                .unwrap();
            c.stdin.take().unwrap().write_all(d.task.last().unwrap().as_bytes()).unwrap();
            let o = c.wait_with_output().unwrap();
            println!("solved {} ({}) {}", d.id, o.status, String::from_utf8_lossy(&o.stderr).lines().last().unwrap_or(""));
        }
    }
    show(true, &mut bad);
    println!("{} drills, {bad} wrong", dealt.len());
    std::process::exit(i32::from(bad > 0));
}
