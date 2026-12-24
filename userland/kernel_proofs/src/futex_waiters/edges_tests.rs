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

//! The edges of a futex call as a program can reach them: an address the
//! wait refuses is refused before it queues anything, a word it cannot read
//! takes it off the queue again, a wake on a futex nobody waits on or with
//! any count wakes at most the live waiters there, and eight threads
//! waiting and waking at once through the kernel's own waiter list lose no
//! waiter and wake none twice.

use super::waiters::{join, leave, leave_early, take_live, Key};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Arc, Mutex};

const WAIT: &str = include_str!("../../../../src/syscall/microkernel/futex/wait.rs");
const WAKE: &str = include_str!("../../../../src/syscall/microkernel/futex/wake.rs");

fn at(text: &str, needle: &str) -> usize {
    text.find(needle).unwrap_or_else(|| panic!("missing `{needle}`"))
}

#[test]
fn a_null_or_unaligned_address_is_refused_before_it_queues() {
    let refuse = at(WAIT, "if vaddr == 0 || (vaddr & 0x3) != 0 {");
    let answer = at(&WAIT[refuse..], "return ERRNO_INVAL;") + refuse;
    let queued = at(WAIT, "join(&mut FUTEX_QUEUE.lock(), key, caller);");
    assert!(answer < queued, "a refused address queued the caller first");
    assert!(
        at(WAIT, "if caller == 0 {") < refuse,
        "the caller is known before the address is read"
    );
}

#[test]
fn a_word_it_cannot_read_takes_the_waiter_off_and_says_efault() {
    let read = at(WAIT, "let read = crate::usercopy::copy_from_user(vaddr, &mut buf);");
    let early = at(WAIT, "if dead || read.is_err() || u32::from_ne_bytes(buf) != expected {");
    let leaves = at(WAIT, "leave_early(&mut FUTEX_QUEUE.lock(), key, caller, super::queue::ended)");
    let says = at(WAIT, "return if read.is_err() { ERRNO_FAULT } else { 0 };");
    let sleeps = at(WAIT, "sleep_until_unless_woken(");
    assert!(read < early && early < leaves && leaves < says && says < sleeps);
}

#[test]
fn a_wake_on_a_futex_nobody_waits_on_wakes_no_one() {
    let none = at(WAKE, "None => Vec::new(),");
    assert!(at(WAKE, "let woke = to_wake.len() as i64;") > none);
    let mut q: BTreeMap<Key, Vec<u32>> = BTreeMap::new();
    join(&mut q, (1, 0x1000), 7);
    assert!(q.get(&(1, 0x2000)).is_none(), "another address of the same group");
    assert!(q.get(&(2, 0x1000)).is_none(), "the same address of another group");
}

#[test]
fn any_count_wakes_at_most_the_live_waiters_and_zero_wakes_all() {
    for n in 0..12u32 {
        for count in [0usize, 1, 2, 5, 11, usize::MAX] {
            let mut waiting: Vec<u32> = (1..=n).collect();
            let woken = take_live(&mut waiting, count, |p| p % 3 == 0);
            let live: Vec<u32> = (1..=n).filter(|p| p % 3 != 0).collect();
            let want = if count == 0 { live.len() } else { count.min(live.len()) };
            assert_eq!(woken, live[..want].to_vec(), "{n} waiting, count {count}");
            assert!(woken.iter().all(|p| p % 3 != 0), "a wake spent on one ended");
            // What stays is what came after the last one taken, in order.
            assert!(waiting.windows(2).all(|w| w[0] < w[1]));
        }
    }
}

/// Eight threads, each a waiter that joins, then either leaves on its own or
/// is taken by a wake of another thread, through the kernel's own list under
/// one lock as FUTEX_QUEUE is. Every waiter ends taken once or gone by its
/// own leave, never both, and the queue ends empty.
#[test]
fn eight_threads_lose_no_waiter_and_wake_none_twice() {
    const THREADS: u32 = 8;
    const ROUNDS: u32 = 2000;
    let key: Key = (1, 0x4000);
    let q: Arc<Mutex<BTreeMap<Key, Vec<u32>>>> = Arc::new(Mutex::new(BTreeMap::new()));
    let woken: Arc<Mutex<Vec<u32>>> = Arc::new(Mutex::new(Vec::new()));
    let left: Arc<Mutex<Vec<u32>>> = Arc::new(Mutex::new(Vec::new()));
    let handles: Vec<_> = (0..THREADS)
        .map(|t| {
            let (q, woken, left) = (q.clone(), woken.clone(), left.clone());
            std::thread::spawn(move || {
                for r in 0..ROUNDS {
                    let me = t * ROUNDS + r + 1;
                    join(&mut q.lock().unwrap(), key, me);
                    if r % 2 == 0 {
                        let mut g = q.lock().unwrap();
                        if let Some(v) = g.get_mut(&key) {
                            let got = take_live(v, 1, |_| false);
                            if v.is_empty() {
                                g.remove(&key);
                            }
                            woken.lock().unwrap().extend(got);
                        }
                    }
                    let mut g = q.lock().unwrap();
                    let listed = g.get(&key).is_some_and(|v| v.contains(&me));
                    leave(&mut g, key, me);
                    if listed {
                        left.lock().unwrap().push(me);
                    }
                }
            })
        })
        .collect();
    for h in handles {
        h.join().unwrap();
    }
    let woken = woken.lock().unwrap().clone();
    let left = left.lock().unwrap().clone();
    let w: BTreeSet<u32> = woken.iter().copied().collect();
    let l: BTreeSet<u32> = left.iter().copied().collect();
    assert_eq!(w.len(), woken.len(), "a waiter woken twice");
    assert!(w.is_disjoint(&l), "a waiter both woken and left by itself");
    assert_eq!(w.len() + l.len(), (THREADS * ROUNDS) as usize, "a waiter lost");
    assert!(q.lock().unwrap().is_empty(), "the queue kept a list");
}

#[test]
fn a_waiter_returning_early_never_spends_its_own_wake_twice() {
    let key: Key = (1, 0x8000);
    let mut q = BTreeMap::new();
    join(&mut q, key, 1);
    join(&mut q, key, 2);
    // Still listed: it leaves and passes nothing on.
    assert_eq!(leave_early(&mut q, key, 1, |_| false), None);
    // Taken by a wake already: the wake goes to the next live one, once.
    let taken = take_live(q.get_mut(&key).unwrap(), 1, |_| false);
    assert_eq!(taken, vec![2]);
    join(&mut q, key, 3);
    assert_eq!(leave_early(&mut q, key, 2, |_| false), Some(3));
    assert!(q.is_empty());
    assert_eq!(leave_early(&mut q, key, 2, |_| false), None, "nobody left to pass it to");
}
