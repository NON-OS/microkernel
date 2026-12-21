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

//! Any run of waits, leaves and wakes on the kernel's futex waiter lists,
//! mounted by path as the kernel builds them: a wake takes live waiters in
//! the order they came and no more than asked, leaves the rest in order,
//! a waiter that leaves early takes itself out or passes its wake on to
//! the next live one, and no list is kept empty.

#![no_main]

extern crate alloc;

use alloc::collections::BTreeMap;
use libfuzzer_sys::fuzz_target;

#[path = "../../../../src/syscall/microkernel/futex/waiters.rs"]
mod waiters;

type Queue = BTreeMap<waiters::Key, Vec<u32>>;

fn step(q: &mut Queue, op: u8, arg: u8, ended_mask: u8) {
    let key = (u32::from(arg & 1), u64::from(arg >> 1 & 1));
    let pid = u32::from(arg >> 2 & 7);
    let ended = |p: u32| ended_mask >> (p & 7) & 1 != 0;
    let before = q.get(&key).cloned().unwrap_or_default();
    match op % 4 {
        0 => {
            waiters::join(q, key, pid);
            assert_eq!(q[&key].last(), Some(&pid));
        }
        1 => {
            waiters::leave(q, key, pid);
            assert!(!q.get(&key).is_some_and(|w| w.contains(&pid)));
        }
        2 => {
            let next = waiters::leave_early(q, key, pid, ended);
            let after = q.get(&key).cloned().unwrap_or_default();
            if before.contains(&pid) {
                assert_eq!(next, None);
                assert_eq!(after, before.iter().copied().filter(|&p| p != pid).collect::<Vec<_>>());
            } else if let Some(n) = next {
                let at = before.iter().position(|&p| p == n).unwrap();
                assert!(!ended(n) && before[..at].iter().all(|&p| ended(p)));
                assert_eq!(after, before[at + 1..]);
            } else {
                assert!(after.is_empty() && before.iter().all(|&p| ended(p)));
            }
        }
        _ => {
            let Some(w) = q.get_mut(&key) else { return };
            let count = usize::from(arg >> 5);
            let woken = waiters::take_live(w, count, ended);
            let cut = before.len() - w.len();
            assert_eq!(w[..], before[cut..]);
            let live: Vec<u32> = before[..cut].iter().copied().filter(|&p| !ended(p)).collect();
            assert_eq!(woken, live);
            assert!(count == 0 || woken.len() <= count);
            assert!(w.is_empty() || count != 0 && woken.len() == count);
            if w.is_empty() {
                q.remove(&key);
            }
        }
    }
    assert!(q.values().all(|w| !w.is_empty()), "no list is kept empty");
}

fuzz_target!(|data: &[u8]| {
    let Some((&ended, steps)) = data.split_first() else { return };
    let mut q = Queue::new();
    for s in steps.chunks_exact(2).take(512) {
        step(&mut q, s[0], s[1], ended);
    }
});
