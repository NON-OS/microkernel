// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU Affero General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.
//
// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
// GNU Affero General Public License for more details.
//
// You should have received a copy of the GNU Affero General Public License
// along with this program. If not, see <https://www.gnu.org/licenses/>.

//! The handshake after VERSIONS ends within one budget, however the relay
//! paces its cells, and reads past at most MAX_IGNORED of them
//! (NKA-2026-122).

use crate::link::budget::{Budget, MAX_IGNORED};

const TOTAL: i64 = 10_000;

#[test]
fn every_read_waits_only_what_is_left_and_none_once_it_is_spent() {
    for start in [0i64, 1, 5_000, i64::MAX - TOTAL, i64::MAX - 1, i64::MAX] {
        let b = Budget::new(start, TOTAL);
        for step in 0..=TOTAL + 2 {
            let now = start.saturating_add(step);
            let want = start.saturating_add(TOTAL).saturating_sub(now);
            assert_eq!(b.wait(now), (want > 0).then_some(want), "{start} {step}");
            assert!(b.wait(now).is_none_or(|w| w <= TOTAL));
        }
    }
}

/// A relay sending a padding cell every 9.9 s: before, each read had its
/// own 10 s and the handshake never ended. Now it ends at 10 s.
#[test]
fn a_relay_that_pads_just_under_the_wait_is_cut_at_the_budget() {
    let mut b = Budget::new(0, TOTAL);
    let (mut now, mut cells) = (0i64, 0u32);
    while let Some(wait) = b.wait(now) {
        assert!(wait >= 1);
        now += 9_900.min(wait);
        cells += 1;
        assert!(b.ignore() && cells < 10, "{cells}");
    }
    assert!(now >= TOTAL && cells <= 2);
}

#[test]
fn at_most_max_ignored_cells_are_read_past() {
    let mut b = Budget::new(0, TOTAL);
    for n in 1..=MAX_IGNORED + 3 {
        assert_eq!(b.ignore(), n <= MAX_IGNORED, "{n}");
    }
}

#[test]
fn the_drain_asks_the_budget_before_each_read_and_counts_what_it_ignores() {
    let pump = include_str!("../../../capsule_net_anon/src/link/pump.rs");
    let at = |s: &str| pump.find(s).unwrap_or(usize::MAX);
    assert!(at("Budget::new(") < at("loop {"));
    assert!(at("loop {") < at("budget.wait(mk_uptime_ms())"));
    assert!(at("budget.wait(mk_uptime_ms())") < at("link.recv(wait)"));
    assert!(at("Next::Ignore if budget.ignore()") < usize::MAX);
    assert_eq!(pump.matches("link.recv(").count(), 1);
}
