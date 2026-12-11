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
//! The recent cache weighing how often as well as how lately, on request:
//! an expert asked for often outlives ones asked for once, where least
//! recently used alone drops it; its count decays, so one not asked for in
//! many half-lives goes like any other; and least recently used stays the
//! default.

use tide_engine::tide::{Recent, SpanBuf};

fn buf() -> Vec<SpanBuf> {
    vec![SpanBuf { base: 0, bytes: vec![0; 100], start: 0, len: 100 }]
}

/// Keeps experts 1, 2 and 3, asks for 1 five times then 2 and 3 once each,
/// so 1 is the least recently used and the most often; then keeps 4.
fn crowded(r: Recent) -> Recent {
    let mut r = r;
    for e in 1..=3 {
        r.keep(0, e, buf());
    }
    for _ in 0..5 {
        r.ask(0, 1);
    }
    r.ask(0, 2);
    r.ask(0, 3);
    r.keep(0, 4, buf());
    r
}

#[test]
fn an_often_used_expert_outlives_the_once_used() {
    let mut lru = crowded(Recent::new(300));
    assert!(!lru.ask(0, 1), "least recently used alone drops the often used");
    let mut lfu = crowded(Recent::new(300).frequent(1000));
    assert!(lfu.ask(0, 1), "weighed by use, the often used stays");
    assert!(!lfu.ask(0, 2), "the once used, least recent of those tied, goes");
}

#[test]
fn a_count_decays_so_an_idle_expert_goes_in_time() {
    let mut r = Recent::new(300).frequent(2);
    for e in 1..=3 {
        r.keep(0, e, buf());
    }
    for _ in 0..5 {
        r.ask(0, 1);
    }
    // Many asks for others: 1 count halves every two, to nothing.
    for _ in 0..20 {
        r.ask(0, 2);
        r.ask(0, 3);
    }
    r.keep(0, 4, buf());
    assert!(!r.ask(0, 1), "idle for many half-lives, the once often used goes");
    assert!(r.ask(0, 2) && r.ask(0, 3) && r.ask(0, 4));
}

#[test]
fn least_recently_used_is_the_default() {
    let mut r = Recent::new(200);
    r.keep(0, 1, buf());
    r.keep(0, 2, buf());
    r.ask(0, 1);
    r.ask(0, 1);
    r.ask(0, 2);
    r.keep(0, 3, buf());
    assert!(!r.ask(0, 1) && r.ask(0, 2) && r.ask(0, 3));
}
