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

//! What a loop counts down by: the clock where there is one, and never less
//! than the waits it asked for.

use crate::ledger_passed::Passed;

#[test]
fn the_clock_counts_what_no_wait_shows() {
    let mut p = Passed::default();
    assert_eq!(p.more(Some(400), 50), 400, "drawing took the rest");
    assert_eq!(p.more(Some(450), 50), 50);
    assert_eq!(p.more(Some(1450), 0), 1000, "a key was held");
}

#[test]
fn with_no_clock_or_a_slow_one_the_waits_count() {
    let mut p = Passed::default();
    let all: u32 = (0..20).map(|_| p.more(None, 50)).sum();
    assert_eq!(all, 1000);
    let mut p = Passed::default();
    let all: u32 = (1..=20).map(|n| p.more(Some(n * 10), 50)).sum();
    assert_eq!(all, 1000, "it ran at a fifth of the time");
}

/// Whichever is ahead: what was told is always the larger of the two.
#[test]
fn what_was_told_never_falls_behind_or_goes_back() {
    let mut b = super::Bytes(31);
    for _ in 0..500 {
        let (mut p, mut clock, mut waited, mut told) = (Passed::default(), 0u32, 0u32, 0u32);
        for _ in 0..200 {
            let (c, w) = (b.next() as u32, b.next() as u32);
            clock += c;
            waited += w;
            told += p.more(Some(clock), w);
            assert_eq!(told, clock.max(waited));
        }
    }
}

#[test]
fn every_countdown_of_the_loader_asks_the_clock() {
    for (name, source) in [
        ("setup", include_str!("../../../src/setup/run.rs")),
        ("menu", include_str!("../../../src/bootmenu/run.rs")),
        ("refusal", include_str!("../../../src/display/boot/refusal/hold.rs")),
    ] {
        assert!(source.contains("Watch::start()") && source.contains("watch.more("), "{name}");
        assert!(!source.contains("ticks"), "{name}");
    }
}
