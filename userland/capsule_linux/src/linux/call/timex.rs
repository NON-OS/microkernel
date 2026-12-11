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

//! adjtimex and clock_adjtime: the state of the wall clock, read and never
//! steered. The kernel alone sets the clock and nothing disciplines it, so
//! a guest reads what Linux reports of a clock no time daemon has touched:
//! unsynchronised, no offset, no frequency error, and the wall time
//! clock_gettime gives. Any change needs CAP_SYS_TIME, which no guest
//! holds, and is EPERM as settimeofday and clock_settime are.

use crate::linux::abi::errno;
use crate::linux::guest::memory::Memory;

use super::now_ms;

/// struct __kernel_timex on x86_64 and arm64.
pub const TIMEX_LEN: usize = 208;
const CLOCK_REALTIME: u64 = 0;
/// The last clock id Linux defines (CLOCK_TAI), and the one id below it
/// that names no clock, the slot CLOCK_SGI_CYCLE left.
const CLOCK_LAST: i32 = 11;
const CLOCK_RETIRED: i32 = 10;
/// The low bits of a negative id that names a clock by a descriptor; any
/// other negative id names the CPU time of a process or a thread.
const CLOCKFD: i32 = 3;
const CLOCKFD_MASK: i32 = 7;
/// ADJ_ADJTIME, and the bit that makes it a read of the pending offset.
const ADJ_ADJTIME: u32 = 0x8000;
const ADJ_OFFSET_READONLY: u32 = 0x2000;
const ADJ_SETOFFSET: u32 = 0x0100;
const STA_UNSYNC: i32 = 0x40;
/// What a call answers while the clock is unsynchronised.
pub const TIME_ERROR: u64 = 5;
/// NTP_PHASE_LIMIT in microseconds: the error Linux states before any sync.
const UNKNOWN_ERROR_US: i64 = 16_000_000;
/// The largest frequency error Linux tolerates, 500 ppm scaled by 2^16.
const TOLERANCE: i64 = 500 << 16;
/// A clock tick of USER_HZ 100, in microseconds.
const TICK_US: i64 = 10_000;
/// The step of the clocks here, one millisecond (clock_getres), as usec.
const PRECISION_US: i64 = 1_000;
/// CLOCK_TAI runs 37 seconds ahead of the wall clock (call/clock.rs).
const TAI: i32 = 37;

/// Whether `modes` only reads: 0, or the read of the offset adjtime still
/// has to apply, which ADJ_SETOFFSET beside it would turn into a change.
pub fn reads(modes: u32) -> bool {
    let adjtime_read = ADJ_ADJTIME | ADJ_OFFSET_READONLY;
    modes == 0 || (modes & adjtime_read == adjtime_read && modes & ADJ_SETOFFSET == 0)
}

/// The struct a read is answered, its modes kept and its time `wall_ms`.
pub fn state(modes: u32, wall_ms: u64) -> [u8; TIMEX_LEN] {
    let mut out = [0u8; TIMEX_LEN];
    let mut put = |at: usize, v: i64| out[at..at + 8].copy_from_slice(&v.to_le_bytes());
    put(0, i64::from(modes));
    put(24, UNKNOWN_ERROR_US);
    put(32, UNKNOWN_ERROR_US);
    put(40, i64::from(STA_UNSYNC));
    put(48, 2);
    put(56, PRECISION_US);
    put(64, TOLERANCE);
    put(72, (wall_ms / 1000) as i64);
    put(80, (wall_ms % 1000 * 1000) as i64);
    put(88, TICK_US);
    out[160..164].copy_from_slice(&TAI.to_le_bytes());
    out
}

/// `adjtimex(buf)`: EFAULT for a struct that cannot be read or written,
/// EPERM for any mode that would change the clock, and TIME_ERROR with the
/// state filled in for a read.
pub fn adjtimex(mem: &impl Memory, a: [u64; 6]) -> u64 {
    wall_clock(mem, a[0])
}

fn wall_clock(mem: &impl Memory, at: u64) -> u64 {
    let Some(asked) = mem.read_at(at, TIMEX_LEN) else {
        return errno::fail(errno::EFAULT);
    };
    let modes = u32::from_le_bytes([asked[0], asked[1], asked[2], asked[3]]);
    if !reads(modes) {
        return errno::fail(errno::EPERM);
    }
    let wall = now_ms(CLOCK_REALTIME).unwrap_or(0);
    match mem.write_at(at, &state(modes, wall)) == TIMEX_LEN as i64 {
        true => errno::ok(TIME_ERROR),
        false => errno::fail(errno::EFAULT),
    }
}

/// `clock_adjtime(clock, buf)`: adjtimex for CLOCK_REALTIME. The struct is
/// read first, as Linux reads it. Then an id that names no clock is EINVAL:
/// one past the last, the retired slot, and a descriptor clock, since no
/// guest holds a descriptor of one. A clock that is there and cannot be
/// adjusted is EOPNOTSUPP, the CPU time clocks of the negative ids too.
pub fn clock_adjtime(mem: &impl Memory, a: [u64; 6]) -> u64 {
    let [clock, at, ..] = a;
    if mem.read_at(at, TIMEX_LEN).is_none() {
        return errno::fail(errno::EFAULT);
    }
    match clock as u32 as i32 {
        c if c == CLOCK_REALTIME as i32 => wall_clock(mem, at),
        c if c < 0 && c & CLOCKFD_MASK == CLOCKFD => errno::fail(errno::EINVAL),
        c if c > CLOCK_LAST || c == CLOCK_RETIRED => errno::fail(errno::EINVAL),
        _ => errno::fail(errno::ENOTSUP),
    }
}
