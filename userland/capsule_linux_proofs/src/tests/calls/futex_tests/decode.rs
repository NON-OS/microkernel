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

//! Each operation decoded, or refused with the errno of Linux.

use crate::linux::abi::errno::{EINVAL, ENOSYS, ENOTSUP};
use crate::linux::call::futex_op::{decode, Cmd};
use crate::linux::guest::futex_pick::MATCH_ANY;

const WAIT: u64 = 0;
const WAKE: u64 = 1;
const REQUEUE: u64 = 3;
const CMP_REQUEUE: u64 = 4;
const WAIT_BITSET: u64 = 9;
const WAKE_BITSET: u64 = 10;
const PRIVATE: u64 = 128;
const REALTIME: u64 = 256;
pub(super) const W: u64 = 0x7000_1000;

/// uaddr, op, uaddr2, val3, and what the decoder answers.
type Row = (u64, u64, u64, u64, Result<Cmd, i64>);

#[test]
fn each_operation_decodes_or_is_refused_with_linux_errno() {
    let table: [Row; 21] = [
        (W, WAIT, 0, 0, Ok(Cmd::Wait { bits: MATCH_ANY, absolute: false })),
        (W, WAIT | PRIVATE, 0, 7, Ok(Cmd::Wait { bits: MATCH_ANY, absolute: false })),
        (W, WAIT_BITSET | PRIVATE | REALTIME, 0, 6, Ok(Cmd::Wait { bits: 6, absolute: true })),
        (W, WAKE | PRIVATE, 0, 0, Ok(Cmd::Wake { bits: MATCH_ANY })),
        (W, WAKE_BITSET, 0, 0x8000_0000, Ok(Cmd::Wake { bits: 0x8000_0000 })),
        (W, REQUEUE, W + 4, 0, Ok(Cmd::Requeue { compare: false })),
        (W, CMP_REQUEUE | PRIVATE, W, 0, Ok(Cmd::Requeue { compare: true })),
        // A zero bitset matches nothing and is refused.
        (W, WAIT_BITSET, 0, 0, Err(EINVAL)),
        (W, WAKE_BITSET, 0, 1 << 32, Err(EINVAL)),
        // The realtime clock is WAIT_BITSET alone.
        (W, WAIT | REALTIME, 0, 0, Err(ENOSYS)),
        (W, WAKE | REALTIME, 0, 0, Err(ENOSYS)),
        // Priority inheritance is ENOTSUP, so the setprotocol of musl says "not
        // supported" and PulseAudio goes on without it.
        (W, 6, 0, 0, Err(ENOTSUP)),
        (W, 6 | PRIVATE, 0, 0, Err(ENOTSUP)),
        (W, 7, 0, 0, Err(ENOTSUP)),
        (W, 8 | PRIVATE, 0, 0, Err(ENOTSUP)),
        (W, 13, 0, 0, Err(ENOTSUP)),
        // Other operations not served here, and bits outside the command, are
        // ENOSYS: 0x200 is not FUTEX_WAIT with a stray bit. FUTEX_WAKE_OP is
        // served before this decoder (wake_op.rs).
        (W, 5, 0, 0, Err(ENOSYS)),
        (W, 0x200, 0, 0, Err(ENOSYS)),
        // A word is four bytes on a four-byte boundary, both of them.
        (W + 2, WAIT, 0, 0, Err(EINVAL)),
        (W + 1, WAKE, 0, 0, Err(EINVAL)),
        (W, CMP_REQUEUE, W + 3, 0, Err(EINVAL)),
    ];
    for (uaddr, op, uaddr2, val3, want) in table {
        assert_eq!(decode(uaddr, op, uaddr2, val3), want, "{uaddr:#x} op {op:#x}");
    }
}

/// The call takes op as an int, so a register holding anything above its
/// low 32 bits is the same operation, FUTEX_WAKE_OP included; it was
/// ENOSYS here, which the futex fuzz target found.
#[test]
fn op_is_read_as_the_int_the_call_takes() {
    let high = 0xffff_ffff_0000_0000u64;
    let wait = Ok(Cmd::Wait { bits: MATCH_ANY, absolute: false });
    assert_eq!(decode(W, high | WAIT, 0, 0), wait);
    assert_eq!(decode(W, 1 << 32 | WAKE | PRIVATE, 0, 0), Ok(Cmd::Wake { bits: MATCH_ANY }));
    assert_eq!(decode(W, high | WAIT | REALTIME, 0, 0), Err(ENOSYS));
    assert!(crate::linux::call::futex_op::is_wake_op(high | 5 | PRIVATE));
}
