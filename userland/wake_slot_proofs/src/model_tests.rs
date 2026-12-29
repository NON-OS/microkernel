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

//! Every interleaving loom's model allows of a sleeper's wake against the
//! other CPUs: a wake left for later is made, or still kept, whatever
//! another CPU keeps or holds meanwhile. The sleeper is a driver parked on
//! its interrupt, which nothing else will wake: a wake lost here left it
//! asleep until a caller's call ran out.

use crate::slot_sync::{AtomicU32, Ordering};
use crate::{slots, sweep_step};
use loom::sync::{Arc, Mutex};
use loom::thread;

const SLEEPER: u32 = 7;
const OTHER: u32 = 9;

fn kept(slots: &[AtomicU32], pid: u32) -> bool {
    slots.iter().any(|s| s.load(Ordering::Acquire) == pid)
}

/// A kept wake whose retry fails, while another CPU keeps a wake of its
/// own: the first is kept still, in the slot left free, never dropped.
#[test]
fn a_wake_whose_retry_fails_is_kept_while_a_slot_is_free() {
    loom::model(|| {
        let s = Arc::new([AtomicU32::new(SLEEPER), AtomicU32::new(0)]);
        let keeper = {
            let s = s.clone();
            thread::spawn(move || assert!(slots::keep(&s[..], OTHER)))
        };
        // The sleeper's state lock is held elsewhere: its retry fails.
        assert!(slots::drain(&s[..], |pid| pid != SLEEPER));
        keeper.join().unwrap();
        assert!(kept(&s[..], SLEEPER), "the sleeper's wake was dropped");
        assert!(slots::pending(&s[..]));
    });
}

/// Two drains on two CPUs and a keeper: the sleeper's wake, failing on its
/// first retry, is made by a later one or kept.
#[test]
fn two_drains_and_a_keeper_lose_no_wake() {
    loom::model(|| {
        let s = Arc::new([AtomicU32::new(SLEEPER), AtomicU32::new(0)]);
        let tries = Arc::new(AtomicU32::new(0));
        let made = Arc::new(AtomicU32::new(0));
        let wake = |tries: &AtomicU32, made: &AtomicU32, pid: u32| {
            if pid == SLEEPER && tries.fetch_add(1, Ordering::AcqRel) == 0 {
                return false;
            }
            if pid == SLEEPER {
                made.fetch_add(1, Ordering::AcqRel);
            }
            true
        };
        let other = {
            let (s, tries, made) = (s.clone(), tries.clone(), made.clone());
            thread::spawn(move || slots::drain(&s[..], |p| wake(&tries, &made, p)))
        };
        let keeper = {
            let s = s.clone();
            thread::spawn(move || slots::keep(&s[..], OTHER))
        };
        let _ = slots::drain(&s[..], |p| wake(&tries, &made, p));
        assert!(other.join().unwrap());
        assert!(keeper.join().unwrap());
        let done = made.load(Ordering::Acquire) > 0;
        assert!(done || kept(&s[..], SLEEPER), "the sleeper's wake was lost");
    });
}

const SLEEPING: u32 = 0;
const READY: u32 = 1;

/// The state lock of a process, a spin lock as the kernel's: one try, which
/// fails while another CPU holds it.
struct StateLock {
    held: AtomicU32,
    state: AtomicU32,
}

impl StateLock {
    fn try_ready(&self) -> bool {
        if self.held.compare_exchange(0, 1, Ordering::AcqRel, Ordering::Acquire).is_err() {
            return false;
        }
        self.state.store(READY, Ordering::Release);
        self.held.store(0, Ordering::Release);
        true
    }
}

/// The tick sweep finds the sleeper's deadline past while another CPU holds
/// its state lock a moment (a pick reading whether it died): the wake
/// cannot be made, and the deadline stays for the next tick, which makes it.
#[test]
fn a_deadline_whose_wake_cannot_be_made_stays_for_the_next_tick() {
    loom::model(|| {
        let table = Arc::new(Mutex::new(Some(5u64)));
        let lock = Arc::new(StateLock { held: AtomicU32::new(0), state: AtomicU32::new(SLEEPING) });
        let holder = {
            let lock = lock.clone();
            thread::spawn(move || {
                while lock.held.compare_exchange(0, 1, Ordering::AcqRel, Ordering::Acquire).is_err()
                {
                    thread::yield_now();
                }
                let _ = lock.state.load(Ordering::Acquire);
                lock.held.store(0, Ordering::Release);
            })
        };
        let sweep = |table: &Mutex<Option<u64>>, lock: &StateLock| {
            let Some(at) = *table.lock().unwrap() else { return };
            let take = |_| *table.lock().unwrap() = None;
            let keep = |_, at| {
                table.lock().unwrap().get_or_insert(at);
            };
            sweep_step::due((SLEEPER, at), take, |_| lock.try_ready(), keep);
        };
        sweep(&table, &lock);
        holder.join().unwrap();
        // The next tick, on any CPU, nothing held.
        sweep(&table, &lock);
        assert_eq!(
            lock.state.load(Ordering::Acquire),
            READY,
            "the sleeper slept past its deadline"
        );
        assert_eq!(*table.lock().unwrap(), None);
    });
}
