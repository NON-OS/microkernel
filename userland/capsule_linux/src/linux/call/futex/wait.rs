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

//! A futex wait: refused, or the thread parked on its word, or on each of
//! the words futex_waitv names.

use crate::linux::abi::errno;
use crate::linux::guest::futex_pick::MATCH_ANY;
use crate::linux::guest::Guest;
use crate::linux::serve::Answer;

pub(super) fn wait(
    guest: &mut Guest,
    tid: u32,
    uaddr: u64,
    val: u64,
    bits: u32,
    until: Result<Option<u64>, u64>,
) -> Answer {
    let until = match until {
        Ok(until) => until,
        Err(refused) => return Answer::value(refused),
    };
    if let Err(e) = holds(guest, uaddr, val) {
        return Answer::value(errno::fail(e));
    }
    park(guest, tid, &[uaddr], bits, until)
}

/// Whether the word at `uaddr` still holds `val`: EFAULT for a word that
/// cannot be read, and EAGAIN for one that changed after the check the caller
/// made and before this one, so the condition it was going to sleep on is false.
pub(super) fn holds(guest: &Guest, uaddr: u64, val: u64) -> Result<(), i64> {
    match super::super::futex_requeue::word(guest, uaddr) {
        None => Err(errno::EFAULT),
        Some(seen) if u64::from(seen) != val & 0xFFFF_FFFF => Err(errno::EAGAIN),
        Some(_) => Ok(()),
    }
}

/// Park `tid` on every word of `words`, in their order, until a wake of one
/// of them or the deadline; ETIMEDOUT for a deadline already passed.
pub(super) fn park(
    guest: &mut Guest,
    tid: u32,
    words: &[u64],
    bits: u32,
    until: Option<u64>,
) -> Answer {
    /* A thread is in one wait at a time; anything left of an old wait goes. */
    guest.forget_futex(tid);
    if let Some(when) = until {
        if when <= super::super::now_ms(super::super::futex_time::CLOCK_MONOTONIC).unwrap_or(0) {
            return Answer::value(errno::fail(errno::ETIMEDOUT));
        }
        guest.futex_until.push((when, tid));
    }
    if bits != MATCH_ANY {
        guest.futex_bits.push((tid, bits));
    }
    guest.waits.extend(words.iter().map(|&word| (tid, word)));
    Answer::Park
}
