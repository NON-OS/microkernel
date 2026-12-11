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

//! Which futex waiters a wake takes. Pure, so the host proofs hold it.

use alloc::vec::Vec;

/// FUTEX_BITSET_MATCH_ANY: the bitset a plain WAIT and WAKE carry.
pub const MATCH_ANY: u32 = u32::MAX;

/// The places in `waits` (thread, word) of the waiters a wake of `uaddr`
/// for `bits` takes, oldest first and at most `count`: those parked on that
/// word whose own bitset, `bits_of`, shares a bit with the wake's. One that
/// shares none is passed over and stays parked, as Linux leaves it, so a
/// wake meant for another waiter can never use up the one it was meant for.
pub fn pick(
    waits: &[(u32, u64)],
    bits_of: impl Fn(u32) -> u32,
    uaddr: u64,
    bits: u32,
    count: u64,
) -> Vec<usize> {
    let wanted =
        |&(_, &(tid, word)): &(usize, &(u32, u64))| word == uaddr && bits_of(tid) & bits != 0;
    let mut out = Vec::new();
    for (at, _) in waits.iter().enumerate().filter(wanted) {
        if out.len() as u64 >= count {
            break;
        }
        out.push(at);
    }
    out
}

/// What the waiter at `at` in `waits` is answered when woken: the place of
/// that word among the words its thread is parked on, in the order it gave
/// them. A thread in a plain wait is parked on one word, so its answer is
/// 0; one in futex_waitv is answered the index of the word that was woken.
pub fn place(waits: &[(u32, u64)], at: usize) -> u64 {
    let Some(&(tid, _)) = waits.get(at) else {
        return 0;
    };
    waits[..at].iter().filter(|&&(t, _)| t == tid).count() as u64
}

/// The threads the waiters at `picked` belong to, oldest first, each with
/// what it is answered and how many of the waiters are its own. Linux queues
/// one waiter for each word of a futex_waitv, a word named twice twice, and
/// a wake counts each one it takes; the thread then answers the place of the
/// last of its words that was woken.
pub fn answers(waits: &[(u32, u64)], picked: &[usize]) -> Vec<(u32, u64, u64)> {
    let mut out: Vec<(u32, u64, u64)> = Vec::new();
    for &at in picked {
        let Some(&(tid, _)) = waits.get(at) else {
            continue;
        };
        match out.iter_mut().find(|(t, _, _)| *t == tid) {
            Some(seen) => (seen.1, seen.2) = (place(waits, at), seen.2 + 1),
            None => out.push((tid, place(waits, at), 1)),
        }
    }
    out
}
