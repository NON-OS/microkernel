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
//! A park for crew tests whose workers the machine runs late: every
//! sleeper is held while the gate is shut, then sleeps until woken.

use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Arc, Condvar, Mutex};
use tide_engine::pool::{Crew, Park};

/// A sleep on a word that holds every sleeper while the gate is shut, and
/// wakes one only when woken and its word has moved.
#[derive(Default)]
pub struct Gate {
    parked: AtomicU32,
    open: AtomicBool,
    lock: Mutex<()>,
    bell: Condvar,
}

impl Gate {
    pub fn release(&self) {
        self.open.store(true, Ordering::Release);
        self.ring();
    }

    fn ring(&self) {
        let _held = self.lock.lock().unwrap_or_else(|p| p.into_inner());
        self.bell.notify_all();
    }
}

/// The park of the gate: a worker the machine has not run yet, then one
/// that sleeps until it is woken.
pub struct Late(Arc<Gate>);

impl Park for Late {
    fn wait(&self, word: &AtomicU32, expected: u32) {
        self.0.parked.fetch_add(1, Ordering::SeqCst);
        let mut held = self.0.lock.lock().unwrap_or_else(|p| p.into_inner());
        while !self.0.open.load(Ordering::Acquire) || word.load(Ordering::Acquire) == expected {
            held = self.0.bell.wait(held).unwrap_or_else(|p| p.into_inner());
        }
    }

    fn wake_all(&self, _: &AtomicU32) {
        self.0.ring();
    }
}

/// `hands` workers, all parked on the first round before any job.
pub fn parked(gate: &Arc<Gate>, hands: u32) -> Arc<Crew<Late>> {
    let c = Arc::new(Crew::new(Late(Arc::clone(gate))));
    for _ in 0..hands {
        let w = Arc::clone(&c);
        std::thread::spawn(move || w.work());
        c.joined();
    }
    while gate.parked.load(Ordering::SeqCst) < hands {
        std::thread::yield_now();
    }
    c
}
