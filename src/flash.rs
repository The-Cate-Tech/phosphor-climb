// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Dennis Walter Godowsky
//! Flash rounds: a minute of quick questions on commands. The questions were written for
//! Climb from Red Hat's public list of objectives and the man pages; none is from an exam.
use crate::drills::Dice;
use serde::Deserialize;
use std::collections::BTreeMap;

pub const SECONDS: u32 = 60;

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Card {
    pub id: String,
    /// The RHCSA skill it belongs to, as a step id
    pub area: String,
    pub q: String,
    /// Four answers, the right one first. They're shuffled when asked.
    pub a: Vec<String>,
    pub why: String,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Bank {
    pub cards: Vec<Card>,
}

/// What a right answer is worth at this many right in a row
pub fn multiplier(combo: u32) -> u32 {
    match combo {
        0..=2 => 1,
        3..=5 => 2,
        _ => 3,
    }
}

impl Bank {
    pub fn load() -> Bank {
        serde_json::from_str(include_str!("../data/flash.json")).expect("data/flash.json is checked by the tests")
    }
    /// Every card once, in an order where the ones you've missed tend to come early
    pub fn deck(&self, miss: &BTreeMap<String, u32>, seed: u64) -> Vec<usize> {
        let mut dice = Dice(seed);
        let mut left: Vec<(usize, usize)> =
            self.cards.iter().enumerate().map(|(i, c)| (i, 1 + 3 * miss.get(&c.id).copied().unwrap_or(0).min(4) as usize)).collect();
        let mut deck = vec![];
        while !left.is_empty() {
            let mut at = dice.roll(left.iter().map(|l| l.1).sum());
            let n = left.iter().position(|l| {
                let here = at < l.1;
                at = at.saturating_sub(l.1);
                here
            });
            deck.push(left.swap_remove(n.unwrap_or(0)).0);
        }
        deck
    }
    /// The answers of a card in a mixed order, and where the right one ended up
    pub fn mixed(&self, card: usize, seed: u64) -> (Vec<&str>, usize) {
        let mut dice = Dice(seed.wrapping_add(card as u64 * 977));
        let mut from: Vec<usize> = (0..4).collect();
        let order: Vec<usize> = (0..4).map(|_| from.swap_remove(dice.roll(from.len()))).collect();
        (order.iter().map(|i| self.cards[card].a[*i].as_str()).collect(), order.iter().position(|i| *i == 0).unwrap_or(0))
    }
}
