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
//! A crew on a park that sleeps as a futex does: a wait returns at once
//! if its word has moved, and otherwise only once a wake names that word.
//! The clock moves one tick a reading, and a round adds its own cost.

use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicU32, AtomicU64, Ordering};
use std::sync::{Arc, Condvar, Mutex};
use std::thread::ThreadId;
use tide_engine::pool::{Crew, Park, Pool};

#[derive(Default)]
pub struct Bed {
    rung: Mutex<HashMap<usize, u64>>,
    bell: Condvar,
    clock: Arc<AtomicU64>,
}

impl Park for Bed {
    fn wait(&self, word: &AtomicU32, expected: u32) {
        let key = word.as_ptr() as usize;
        let mut rung = self.rung.lock().unwrap();
        if word.load(Ordering::Acquire) != expected {
            return;
        }
        let once = rung.get(&key).copied();
        while rung.get(&key).copied() == once {
            rung = self.bell.wait(rung).unwrap();
        }
    }
    fn wake_all(&self, word: &AtomicU32) {
        *self.rung.lock().unwrap().entry(word.as_ptr() as usize).or_default() += 1;
        self.bell.notify_all();
    }
    fn now(&self) -> u64 {
        self.clock.fetch_add(1, Ordering::Relaxed) + 1
    }
}

/// A crew of `hands` workers on a `Bed`, and its clock.
pub fn crew(hands: u32) -> (Arc<Crew<Bed>>, Arc<AtomicU64>) {
    let clock = Arc::new(AtomicU64::new(0));
    let c = Arc::new(Crew::new(Bed { clock: Arc::clone(&clock), ..Bed::default() }));
    for _ in 0..hands {
        let w = Arc::clone(&c);
        std::thread::spawn(move || w.work());
        c.joined();
    }
    (c, clock)
}

/// One round of 64 chunks, checked against one thread: the width it ran
/// at and how many threads ran it. A round at a width above `cheap`
/// costs 1000 ticks, as waking workers costs a guest.
pub fn round(c: &Crew<Bed>, clock: &AtomicU64, cheap: u32) -> (u32, usize) {
    let ran = Mutex::new(HashSet::<ThreadId>::new());
    let width = AtomicU32::new(0);
    let mut data = vec![0f32; 256];
    c.chunks(&mut data, 4, &|i, chunk| {
        if i == 0 {
            width.store(c.width(), Ordering::Relaxed);
            if c.width() > cheap {
                clock.fetch_add(1000, Ordering::Relaxed);
            }
        }
        (0..200).for_each(|k| _ = std::hint::black_box(k));
        ran.lock().unwrap().insert(std::thread::current().id());
        chunk.iter_mut().enumerate().for_each(|(j, v)| *v = (i * 4 + j) as f32);
    });
    assert!(data.iter().enumerate().all(|(k, v)| *v == k as f32));
    (width.into_inner(), ran.into_inner().unwrap().len())
}
