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

//! What Linux makes of the arguments of a futex call, written out from its
//! do_futex, futex_wake and futex_atomic_op_inuser and its own numbers
//! (<linux/futex.h>, <asm-generic/errno.h>), so the shipped decoders are
//! held to the kernel and not to themselves. The operations this
//! personality refuses on purpose are refused as call/futex_op/cmd.rs
//! documents: priority inheritance ENOTSUP, the realtime clock beside
//! anything but WAIT_BITSET ENOSYS. For the fuzz target and the tests.

use alloc::vec::Vec;

use super::futex_op::Cmd;
use crate::linux::guest::futex_pick::MATCH_ANY;

pub const EAGAIN: i64 = 11;
pub const EINVAL: i64 = 22;
pub const ENOSYS: i64 = 38;
pub const ENOTSUP: i64 = 95;

/// The command in `op`, which the call takes as an int, so only its low
/// 32 bits are read.
pub fn linux_decode(uaddr: u64, op: u64, uaddr2: u64, val3: u64) -> Result<Cmd, i64> {
    let (op, bits) = (op as u32, val3 as u32);
    let cmd = op & !(128 | 256);
    let got = match cmd {
        _ if op & 256 != 0 && cmd != 9 => return Err(ENOSYS),
        6 | 7 | 8 | 11 | 12 | 13 => return Err(ENOTSUP),
        0 => Cmd::Wait { bits: MATCH_ANY, absolute: false },
        9 if bits != 0 => Cmd::Wait { bits, absolute: true },
        1 => Cmd::Wake { bits: MATCH_ANY },
        10 if bits != 0 => Cmd::Wake { bits },
        3 | 4 => Cmd::Requeue { compare: cmd == 4 },
        9 | 10 => return Err(EINVAL),
        _ => return Err(ENOSYS),
    };
    let both = matches!(got, Cmd::Requeue { .. });
    match !uaddr.is_multiple_of(4) || both && !uaddr2.is_multiple_of(4) {
        true => Err(EINVAL),
        false => Ok(got),
    }
}

/// FUTEX_WAKE_OP `val3` on a second word holding `old`: the word after
/// the operation, and whether the old value passes the comparison.
pub fn linux_wake_op(val3: u64, old: u32) -> Result<(u32, bool), i64> {
    let e = val3 as u32;
    let (op, cmp) = (e >> 28 & 7, e >> 24 & 15);
    let mut oparg = ((e >> 12 & 0xfff) as i32) << 20 >> 20;
    let cmparg = ((e & 0xfff) as i32) << 20 >> 20;
    if e >> 31 != 0 {
        oparg = 1 << (oparg & 31);
    }
    if op > 4 || cmp > 5 {
        return Err(ENOSYS);
    }
    let arg = oparg as u32;
    let new = [arg, old.wrapping_add(arg), old | arg, old & !arg, old ^ arg][op as usize];
    let o = old as i32;
    let pass = [o == cmparg, o != cmparg, o < cmparg, o <= cmparg, o > cmparg, o >= cmparg];
    Ok((new, pass[cmp as usize]))
}

/// How many waiters a wake of `val` may take: an int, and futex_wake takes
/// one before it compares, so zero or less is one.
pub fn linux_wake_count(val: u64) -> u64 {
    (val as u32 as i32).max(1) as u64
}

/// futex_requeue walk of the waiters on `from`, oldest first, for counts
/// already checked non-negative: the first `nr_wake` woken, the next
/// `nr_requeue` moved to `to`, and the answer, every one it took, for
/// FUTEX_REQUEUE and FUTEX_CMP_REQUEUE alike.
pub fn linux_requeue(waits: &[(u32, u64)], from: u64, nr_wake: i64, nr_requeue: i64) -> Requeued {
    let (mut woken, mut moved, mut task_count) = (Vec::new(), Vec::new(), 0i64);
    for &(tid, word) in waits {
        if task_count - nr_wake >= nr_requeue {
            break;
        }
        if word != from {
            continue;
        }
        task_count += 1;
        if task_count <= nr_wake {
            woken.push(tid)
        } else {
            moved.push(tid)
        }
    }
    Requeued { woken, moved, answer: task_count }
}

/// The threads a requeue woke and moved, and what the call answers.
pub struct Requeued {
    pub woken: Vec<u32>,
    pub moved: Vec<u32>,
    pub answer: i64,
}
