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
//! A crew that times its rounds: where a round that takes workers costs
//! more than the poster alone, the search holds the poster alone, the
//! workers rest, and a new search wakes them again; every round gives
//! what one thread gives throughout. A host with no clock keeps every
//! worker in every round.

use std::sync::atomic::{AtomicU32, AtomicU64, Ordering};
use std::sync::Arc;
use tide_engine::pool::{Crew, Park, Pool, HOLD, SEARCH};

/// A clock that moves one tick a reading; the rounds add their own cost.
#[derive(Default)]
struct Ticks(Arc<AtomicU64>);

impl Park for Ticks {
    fn wait(&self, word: &AtomicU32, expected: u32) {
        while word.load(Ordering::Acquire) == expected {
            std::thread::yield_now();
        }
    }
    fn wake_all(&self, _: &AtomicU32) {}
    fn now(&self) -> u64 {
        self.0.fetch_add(1, Ordering::Relaxed) + 1
    }
}

fn crew(hands: u32) -> (Arc<Crew<Ticks>>, Arc<AtomicU64>) {
    let clock = Arc::new(AtomicU64::new(0));
    let c = Arc::new(Crew::new(Ticks(Arc::clone(&clock))));
    for _ in 0..hands {
        let w = Arc::clone(&c);
        std::thread::spawn(move || w.work());
        c.joined();
    }
    (c, clock)
}

/// Posts `rounds` rounds of 64 chunks, each checked whole; whether any
/// round took workers. That is the choice of the crew, not of the host
/// scheduler, which may run a loaded test with no worker in time for a chunk.
fn post(c: &Crew<Ticks>, clock: &AtomicU64, rounds: u32) -> bool {
    let mut took = false;
    for r in 0..rounds {
        took |= c.width() > 0;
        let mut data = vec![0f32; 256];
        c.chunks(&mut data, 4, &|i, chunk| {
            // A round that takes workers costs a guest the waking of them.
            if i == 0 && c.width() > 0 {
                clock.fetch_add(1000, Ordering::Relaxed);
            }
            // Some work, so a worker that is awake takes a share.
            (0..200).for_each(|k| _ = std::hint::black_box(k));
            chunk.iter_mut().enumerate().for_each(|(j, v)| *v = (i * 4 + j) as f32 + r as f32);
        });
        assert!(data.iter().enumerate().all(|(k, v)| *v == k as f32 + r as f32), "round {r}");
    }
    took
}

#[test]
fn costly_workers_are_left_out_then_searched_for_again() {
    let (c, clock) = crew(3);
    assert_eq!(c.width(), 3, "every worker before a search ends");
    post(&c, &clock, SEARCH);
    assert_eq!(c.width(), 0, "the poster alone, once the search ends");
    let before = c.counts();
    post(&c, &clock, HOLD);
    let held = c.counts().since(before);
    assert_eq!(held.chunks, held.own, "no worker ran a chunk while held out");
    assert!(post(&c, &clock, SEARCH / 2), "woken again");
}

/// A park with no clock.
struct Blind;

impl Park for Blind {
    fn wait(&self, word: &AtomicU32, expected: u32) {
        while word.load(Ordering::Acquire) == expected {
            std::thread::yield_now();
        }
    }
    fn wake_all(&self, _: &AtomicU32) {}
}

#[test]
fn a_host_with_no_clock_keeps_every_worker() {
    let c = Arc::new(Crew::new(Blind));
    for _ in 0..2 {
        let w = Arc::clone(&c);
        std::thread::spawn(move || w.work());
        c.joined();
    }
    for _ in 0..SEARCH + 8 {
        let mut data = vec![0f32; 64];
        c.chunks(&mut data, 4, &|i, chunk| chunk.fill(i as f32));
        assert_eq!(c.width(), 2);
    }
}
