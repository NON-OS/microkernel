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

//! What a futex call asks for, decoded and checked as Linux do_futex checks
//! it before any word is read. Pure, so the host proofs hold every refusal.

use crate::linux::abi::errno;
use crate::linux::guest::futex_pick::MATCH_ANY;

const FUTEX_WAIT: u64 = 0;
const FUTEX_WAKE: u64 = 1;
const FUTEX_REQUEUE: u64 = 3;
const FUTEX_CMP_REQUEUE: u64 = 4;
const FUTEX_WAIT_BITSET: u64 = 9;
const FUTEX_WAKE_BITSET: u64 = 10;
const FUTEX_PRIVATE_FLAG: u64 = 128;
const FUTEX_CLOCK_REALTIME: u64 = 256;
/// The priority-inheritance operations: LOCK_PI, UNLOCK_PI, TRYLOCK_PI,
/// WAIT_REQUEUE_PI, CMP_REQUEUE_PI and LOCK_PI2.
const PI: [u64; 6] = [6, 7, 8, 11, 12, 13];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Cmd {
    /// Wait while the word holds the value, to be woken by a wake whose
    /// bitset meets `bits`. The timeout of WAIT_BITSET is a deadline, WAIT a
    /// distance from now.
    Wait { bits: u32, absolute: bool },
    /// Wake waiters on the word whose bitset meets `bits`.
    Wake { bits: u32 },
    /// Wake some waiters and move more to a second word; `compare` for
    /// CMP_REQUEUE, which first checks the word holds val3.
    Requeue { compare: bool },
}

/// `futex(uaddr, op, val, timeout or val2, uaddr2, val3)` command, or the
/// errno Linux refuses it with: FUTEX_CLOCK_REALTIME on anything but
/// WAIT_BITSET, and any operation not served, ENOSYS; a zero bitset, and a
/// word not on a four-byte boundary, EINVAL. Priority inheritance is
/// ENOTSUP, the answer POSIX gives for a protocol a system lacks: musl
/// pthread_mutexattr_setprotocol probes with FUTEX_LOCK_PI and returns its
/// errno, and PulseAudio (Telegram audio) aborts on any but 0 or ENOTSUP.
pub fn decode(uaddr: u64, op: u64, uaddr2: u64, val3: u64) -> Result<Cmd, i64> {
    /* op is an int: whatever the register holds above it is not read. */
    let op = op as u32 as u64;
    let cmd = op & !(FUTEX_PRIVATE_FLAG | FUTEX_CLOCK_REALTIME);
    if op & FUTEX_CLOCK_REALTIME != 0 && cmd != FUTEX_WAIT_BITSET {
        return Err(errno::ENOSYS);
    }
    if PI.contains(&cmd) {
        return Err(errno::ENOTSUP);
    }
    let bits = val3 as u32;
    let got = match cmd {
        FUTEX_WAIT => Cmd::Wait { bits: MATCH_ANY, absolute: false },
        FUTEX_WAIT_BITSET => Cmd::Wait { bits, absolute: true },
        FUTEX_WAKE => Cmd::Wake { bits: MATCH_ANY },
        FUTEX_WAKE_BITSET => Cmd::Wake { bits },
        FUTEX_REQUEUE => Cmd::Requeue { compare: false },
        FUTEX_CMP_REQUEUE => Cmd::Requeue { compare: true },
        _ => return Err(errno::ENOSYS),
    };
    if matches!(got, Cmd::Wait { bits: 0, .. } | Cmd::Wake { bits: 0 }) {
        return Err(errno::EINVAL);
    }
    let requeues = matches!(got, Cmd::Requeue { .. });
    if !uaddr.is_multiple_of(4) || (requeues && !uaddr2.is_multiple_of(4)) {
        return Err(errno::EINVAL);
    }
    Ok(got)
}
