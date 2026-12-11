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

//! A busy serve loop makes room for the directory fetch and the gateway dial
//! once a second (NKA-2026-071): a client polling before the first fetch
//! no longer starves them.

#[path = "../../capsule_net_nym/src/server/busy_gap.rs"]
mod busy_gap;

use busy_gap::{due, BUSY_GAP_MS};

/// The loop as runner.rs drives it under a client polling every `poll` ms
/// for `span` ms: how many turns the fetch and dial get.
fn turns(poll: u64, span: u64) -> u64 {
    let (mut last, mut n) = (0u64, 0u64);
    let mut now = 1;
    while now <= span {
        if due(now, last) {
            last = now;
            n += 1;
        }
        now += poll;
    }
    n
}

#[test]
fn a_polling_client_leaves_a_turn_each_second() {
    let span = 10_000;
    for poll in [1u64, 10, 100, 999] {
        let n = turns(poll, span);
        let (least, most) = (span / (BUSY_GAP_MS + poll), span / BUSY_GAP_MS + 1);
        assert!(n >= least && n <= most, "poll every {poll} ms: {n} turns in 10 s");
    }
}

#[test]
fn the_gap_holds_at_its_edges() {
    assert!(due(5, 0), "never taken");
    assert!(!due(1_000 + BUSY_GAP_MS - 1, 1_000));
    assert!(due(1_000 + BUSY_GAP_MS, 1_000));
    assert!(due(500, 1_000), "a clock that went back");
    assert!(due(u64::MAX, 1) && !due(u64::MAX, u64::MAX - 1));
}

#[test]
fn the_serve_path_asks_for_the_turn_after_each_request() {
    let runner = include_str!("../../capsule_net_nym/src/server/runner.rs");
    let at = |s: &str| runner.find(s).unwrap_or(usize::MAX);
    let serve = at("super::serve_one::serve_one(sender, &mut rx[..n as usize], &mut tx);");
    let turn = at("super::busy_ticks::busy_ticks();");
    assert!(serve < turn && turn < usize::MAX, "the serve path takes the turn");
    let ticks = include_str!("../../capsule_net_nym/src/server/busy_ticks.rs");
    let at = |s: &str| ticks.find(s).unwrap_or(usize::MAX);
    assert!(at("if !due(now, LAST.load(Ordering::Relaxed))") < at("directory_tick()"));
    assert!(at("directory_tick()") < at("connect_tick()"));
}
