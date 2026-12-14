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
//! The crew asks the host for a wake only while a worker sleeps: rounds
//! posted while every worker is awake make no wake call, a worker that
//! has slept and woken no longer counts as asleep, and a worker asleep is
//! still woken and runs chunks.

use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Arc, Condvar, Mutex};
use std::time::Duration;
use tide_engine::pool::{Crew, Park, Pool};

/// A sleep on a word that counts its sleepers and the wakes asked of it.
#[derive(Default)]
struct Count {
    early: bool,
    sleeping: AtomicU32,
    wakes: AtomicU32,
    lock: Mutex<()>,
    bell: Condvar,
}

/// The park a crew owns, sharing its count with the test.
struct Hold(Arc<Count>);

impl Park for Hold {
    fn wait(&self, word: &AtomicU32, expected: u32) {
        self.0.sleeping.fetch_add(1, Ordering::SeqCst);
        if self.0.early {
            // A wait may return early: this one always does.
            return;
        }
        let mut held = self.0.lock.lock().unwrap_or_else(|p| p.into_inner());
        while word.load(Ordering::Acquire) == expected {
            held = self.0.bell.wait(held).unwrap_or_else(|p| p.into_inner());
        }
    }

    fn wake_all(&self, _: &AtomicU32) {
        self.0.wakes.fetch_add(1, Ordering::SeqCst);
        let _held = self.0.lock.lock().unwrap_or_else(|p| p.into_inner());
        self.0.bell.notify_all();
    }
}

#[test]
fn rounds_with_no_worker_asleep_ask_no_wake() {
    let park = Arc::new(Count::default());
    let c = Crew::new(Hold(Arc::clone(&park)));
    // Two hands counted in whose threads run elsewhere, never parked.
    c.joined();
    c.joined();
    for round in 0..100usize {
        let mut data = vec![0f32; 64 + round];
        c.chunks(&mut data, 8, &|i, chunk| chunk.fill(i as f32));
        assert!(data.chunks(8).enumerate().all(|(i, ch)| ch.iter().all(|v| *v == i as f32)));
    }
    assert_eq!(park.wakes.load(Ordering::SeqCst), 0, "a wake asked with no one asleep");
}

#[test]
fn a_worker_asleep_is_woken_and_runs_chunks() {
    let park = Arc::new(Count::default());
    let c = Arc::new(Crew::new(Hold(Arc::clone(&park))));
    let w = Arc::clone(&c);
    std::thread::spawn(move || w.work());
    c.joined();
    while park.sleeping.load(Ordering::SeqCst) < 1 {
        std::thread::yield_now();
    }
    // The poster is slow on each chunk, so a woken worker takes some.
    let poster = std::thread::current().id();
    let elsewhere = AtomicBool::new(false);
    let mut data = vec![0f32; 64 * 8];
    c.chunks(&mut data, 8, &|i, chunk| {
        let mine = std::thread::current().id() == poster;
        elsewhere.fetch_or(!mine, Ordering::Relaxed);
        if mine {
            std::thread::sleep(Duration::from_millis(5));
        }
        chunk.fill(i as f32);
    });
    assert!(data.chunks(8).enumerate().all(|(i, ch)| ch.iter().all(|v| *v == i as f32)));
    assert!(park.wakes.load(Ordering::SeqCst) >= 1, "the sleeper was never woken");
    assert!(elsewhere.into_inner(), "the woken worker ran no chunk");
}

#[test]
fn a_worker_back_from_its_sleep_is_not_counted_asleep() {
    let park = Arc::new(Count { early: true, ..Count::default() });
    let c = Arc::new(Crew::new(Hold(Arc::clone(&park))));
    let w = Arc::clone(&c);
    std::thread::spawn(move || w.work());
    c.joined();
    while park.sleeping.load(Ordering::SeqCst) < 1 {
        std::thread::yield_now();
    }
    // The worker has slept and is back polling: a round finds it awake
    // unless it posts in the instant of a sleep.
    for _ in 0..200 {
        let mut data = vec![0f32; 64];
        c.chunks(&mut data, 8, &|i, chunk| chunk.fill(i as f32));
    }
    let wakes = park.wakes.load(Ordering::SeqCst);
    assert!(wakes < 100, "{wakes} of 200 rounds asked a wake of an awake worker");
}
