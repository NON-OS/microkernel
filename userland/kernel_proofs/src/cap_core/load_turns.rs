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

//! The one lock the threads of a load test share, with a leader (a revoke,
//! a close, the end of a process) that acts only on the state it races: it
//! names that state and sleeps until a step makes it, and while such a
//! state holds the other threads pause, so it is still there when the
//! leader takes the lock. A leader that looked on a clock instead missed
//! it on a loaded host: the lock hands one thread long runs of steps, and
//! a landed copy or a queued call came and went between its looks.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Condvar, Mutex};
use std::time::Duration;

/// How long a leader waits for its state before the test fails: only a
/// state that can no longer come, as after a lost wake, runs this out.
const LIMIT: Duration = Duration::from_secs(60);

/// A leader waiting: its number, and the state it waits for.
type Want<T> = (u64, fn(&T) -> bool);

struct Shared<T> {
    world: T,
    wants: Vec<Want<T>>,
    next: u64,
}

pub struct Turns<T> {
    shared: Mutex<Shared<T>>,
    moved: Condvar,
    stopped: AtomicBool,
}

impl<T> Turns<T> {
    pub fn new(world: T) -> Self {
        let shared = Mutex::new(Shared { world, wants: Vec::new(), next: 0 });
        Self { shared, moved: Condvar::new(), stopped: AtomicBool::new(false) }
    }

    pub fn stopped(&self) -> bool {
        self.stopped.load(Ordering::Relaxed)
    }

    pub fn stop(&self) {
        self.stopped.store(true, Ordering::Relaxed);
    }

    /// One step of a thread: it waits while a leader has its state, so the
    /// step cannot take that state away, then steps and wakes the leaders
    /// to look again.
    pub fn step<R>(&self, f: impl FnOnce(&mut T) -> R) -> R {
        let held = self.shared.lock().unwrap();
        let busy = |s: &mut Shared<T>| s.wants.iter().any(|(_, ready)| ready(&s.world));
        let mut held = self.moved.wait_while(held, busy).unwrap();
        let out = f(&mut held.world);
        drop(held);
        self.moved.notify_all();
        out
    }

    /// A step with no wait, for the last turn of a thread once the test
    /// has stopped, when no leader is left to wait for.
    pub fn last<R>(&self, f: impl FnOnce(&mut T) -> R) -> R {
        f(&mut self.shared.lock().unwrap().world)
    }

    /// Wait until `ready` holds, then run `act` on that state under the
    /// same lock. Fails the test, naming `what`, if it never comes.
    pub fn at<R>(&self, what: &str, ready: fn(&T) -> bool, act: impl FnOnce(&mut T) -> R) -> R {
        let mut held = self.shared.lock().unwrap();
        let id = held.next;
        held.next = id.checked_add(1).unwrap();
        held.wants.push((id, ready));
        let (mut held, waited) =
            self.moved.wait_timeout_while(held, LIMIT, |s| !ready(&s.world)).unwrap();
        assert!(!waited.timed_out(), "waited {LIMIT:?} for {what}");
        let out = act(&mut held.world);
        held.wants.retain(|&(other, _)| other != id);
        drop(held);
        self.moved.notify_all();
        out
    }

    pub fn into_world(self) -> T {
        self.shared.into_inner().unwrap().world
    }
}
