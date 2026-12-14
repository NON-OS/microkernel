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
//! A crew that times its rounds, on a park that sleeps as a futex does:
//! a round takes no worker beyond its width, a round the poster runs
//! alone asks the host for no wake, and the workers a held width leaves
//! out sleep until a new search wakes them.

use crate::crew_bed::{crew, round};
use std::collections::HashSet;
use std::time::{Duration, Instant};
use tide_engine::pool::{HOLD, SEARCH};

#[test]
fn a_round_takes_no_worker_beyond_its_width() {
    let (c, clock) = crew(3);
    let mut seen = HashSet::new();
    for _ in 0..SEARCH / 2 {
        let (width, threads) = round(&c, &clock, u32::MAX);
        assert!(threads as u32 <= width + 1, "{threads} threads at width {width}");
        seen.insert(width);
    }
    assert!(seen.contains(&1) && seen.contains(&0), "{seen:?}");
}

#[test]
fn a_round_run_alone_wakes_no_one() {
    let (c, clock) = crew(3);
    let mut alone = 0;
    for _ in 0..90 {
        // Long enough for the workers to stop polling and sleep.
        std::thread::sleep(Duration::from_millis(2));
        let before = c.counts().wakes;
        let (width, _) = round(&c, &clock, u32::MAX);
        if width == 0 {
            alone += 1;
            assert_eq!(c.counts().wakes, before, "a wake asked for no worker");
        }
    }
    assert!(alone > 0);
}

#[test]
fn workers_held_out_sleep_until_a_search_wakes_them() {
    // Width 3 costs more; 1 and 0 cost the same, so the wider is held.
    let (c, clock) = crew(3);
    (0..SEARCH).for_each(|_| _ = round(&c, &clock, 1));
    assert_eq!(c.width(), 1);
    for _ in 0..HOLD {
        let (width, threads) = round(&c, &clock, 1);
        assert!(width == 1 && threads <= 2, "{threads} threads held at width {width}");
    }
    // A worker left asleep never takes a share again; one woken does,
    // once the system runs it. Every width now costs the same, so the
    // next search holds them all.
    let start = Instant::now();
    while round(&c, &clock, u32::MAX).1 < 4 {
        assert!(start.elapsed() < Duration::from_secs(20), "no worker woke for the search");
    }
}
