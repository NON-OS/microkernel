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
//! The counts of a crew: rounds posted, their chunks and those the poster
//! ran, rounds it closed with a worker inside, naps and wakes, and the
//! text of them a booted run prints on its `[TIDE-POOL]` line.

use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Condvar, Mutex};
use std::time::Duration;
use tide_engine::pool::{Counts, Crew, Park, Pool};

/// A sleep on a word, woken by a bell.
#[derive(Default)]
struct Bell(Mutex<()>, Condvar);

struct Ring(Arc<Bell>);

impl Park for Ring {
    fn wait(&self, word: &AtomicU32, expected: u32) {
        let mut held = self.0 .0.lock().unwrap_or_else(|p| p.into_inner());
        while word.load(Ordering::Acquire) == expected {
            held = self.0 .1.wait(held).unwrap_or_else(|p| p.into_inner());
        }
    }

    fn wake_all(&self, _: &AtomicU32) {
        let _held = self.0 .0.lock().unwrap_or_else(|p| p.into_inner());
        self.0 .1.notify_all();
    }
}

/// Posts a round of `chunks` chunks; a chunk takes `poster` ms on the
/// posting thread and `worker` ms on any other.
fn post(c: &Crew<Ring>, chunks: usize, poster: u64, worker: u64) {
    let me = std::thread::current().id();
    let mut data = vec![0f32; chunks * 8];
    c.chunks(&mut data, 8, &|i, chunk| {
        let ms = if std::thread::current().id() == me { poster } else { worker };
        std::thread::sleep(Duration::from_millis(ms));
        chunk.fill(i as f32);
    });
    assert!(data.chunks(8).enumerate().all(|(i, ch)| ch.iter().all(|v| *v == i as f32)));
}

#[test]
fn rounds_run_by_the_poster_alone_are_counted_as_its_own() {
    let c = Crew::new(Ring(Arc::default()));
    post(&c, 8, 0, 0);
    assert_eq!(c.counts(), Counts::default(), "a crew with no hands posts no round");
    // Two hands counted in whose threads never run.
    c.joined();
    c.joined();
    let before = c.counts();
    (0..10).for_each(|_| post(&c, 8, 0, 0));
    let want = Counts { rounds: 10, chunks: 80, own: 80, ..Counts::default() };
    assert_eq!(c.counts().since(before), want);
}

#[test]
fn a_worker_woken_from_its_nap_is_counted_with_its_chunks() {
    let c = Arc::new(Crew::new(Ring(Arc::default())));
    let w = Arc::clone(&c);
    std::thread::spawn(move || w.work());
    c.joined();
    while c.counts().naps < 1 {
        std::thread::yield_now();
    }
    // The worker is slower than the poster, which so ends its share
    // first and waits for the chunk the worker still runs.
    post(&c, 32, 2, 200);
    let n = c.counts();
    assert_eq!((n.rounds, n.chunks, n.waited), (1, 32, 1), "{n:?}");
    assert!(n.own < 32, "the woken worker ran no chunk: {n:?}");
    assert!(n.wakes >= 1, "the nap was never woken: {n:?}");
}

#[test]
fn the_text_of_the_counts_names_each() {
    let c = Counts { rounds: 9, chunks: 40, own: 25, waited: 3, naps: 2, wakes: 4 };
    assert_eq!(
        format!("{c}"),
        "9 rounds, 40 chunks, 15 run by workers; 3 rounds waited on a worker, 2 naps, 4 wakes"
    );
}

#[test]
fn counts_since_others_are_each_the_difference() {
    let now = Counts { rounds: 90, chunks: 80, own: 70, waited: 60, naps: 50, wakes: 40 };
    let then = Counts { rounds: 1, chunks: 2, own: 3, waited: 4, naps: 5, wakes: 6 };
    let want = Counts { rounds: 89, chunks: 78, own: 67, waited: 56, naps: 45, wakes: 34 };
    assert_eq!(now.since(then), want);
}
