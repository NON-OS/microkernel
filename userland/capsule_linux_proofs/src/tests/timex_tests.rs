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

//! adjtimex and clock_adjtime (call/timex.rs): a read is answered the
//! state of a clock nothing disciplines, with the wall time of the host
//! clock; any mode that would change the clock is EPERM and leaves the
//! struct as it was; a struct that cannot be read or written is EFAULT.

use std::cell::RefCell;

use crate::linux::abi::errno::{fail, EFAULT, EINVAL, ENOTSUP, EPERM};
use crate::linux::call::set_now;
use crate::linux::call::timex::{adjtimex, clock_adjtime, reads, TIMEX_LEN};
use crate::linux::guest::memory::Memory;

const AT: u64 = 0x4000;
/// TIME_ERROR: what Linux answers while the clock is unsynchronised.
const TIME_ERROR: u64 = 5;
/// adjtimex(AT), and beside the struct what the call must never read.
const ASK: [u64; 6] = [AT, 0, 9, 9, 9, 9];

/// A struct timex at AT; `open` is whether it can be written.
struct Mem(RefCell<Vec<u8>>, bool);

impl Memory for Mem {
    fn read_at(&self, at: u64, len: usize) -> Option<Vec<u8>> {
        let from = usize::try_from(at.checked_sub(AT)?).ok()?;
        self.0.borrow().get(from..from.checked_add(len)?).map(<[u8]>::to_vec)
    }

    fn write_at(&self, at: u64, bytes: &[u8]) -> i64 {
        let from = (at - AT) as usize;
        match (self.1, self.0.borrow_mut().get_mut(from..from + bytes.len())) {
            (true, Some(span)) => {
                span.copy_from_slice(bytes);
                bytes.len() as i64
            }
            _ => -EFAULT,
        }
    }
}

fn asked(modes: u32) -> Mem {
    let mut raw = vec![0xAAu8; TIMEX_LEN];
    raw[..4].copy_from_slice(&modes.to_le_bytes());
    Mem(RefCell::new(raw), true)
}

fn long(m: &Mem, at: usize) -> i64 {
    i64::from_le_bytes(m.0.borrow()[at..at + 8].try_into().unwrap())
}

#[test]
fn a_read_is_answered_an_unsynchronised_clock_at_the_wall_time() {
    set_now(5, 1_700_000_123_456);
    let m = asked(0);
    assert_eq!(adjtimex(&m, ASK), TIME_ERROR);
    assert_eq!((long(&m, 8), long(&m, 16)), (0, 0), "no offset, no frequency error");
    assert_eq!((long(&m, 24), long(&m, 32)), (16_000_000, 16_000_000), "maxerror, esterror");
    assert_eq!(long(&m, 40), 0x40, "STA_UNSYNC");
    assert_eq!((long(&m, 48), long(&m, 56), long(&m, 64)), (2, 1000, 500 << 16));
    assert_eq!((long(&m, 72), long(&m, 80)), (1_700_000_123, 456_000), "seconds, microseconds");
    assert_eq!(long(&m, 88), 10_000, "tick");
    assert_eq!(m.0.borrow()[160..164], 37i32.to_le_bytes(), "tai, as CLOCK_TAI runs");
    assert!(m.0.borrow()[96..160].iter().chain(&m.0.borrow()[164..]).all(|b| *b == 0));
}

#[test]
fn only_a_read_is_served() {
    assert!(reads(0) && reads(0xa001), "0 and ADJ_OFFSET_SS_READ");
    for modes in [0x0001, 0x0002, 0x0010, 0x4000, 0x8001, 0x8000, 0x2000, 0xffff] {
        assert!(!reads(modes), "{modes:#x}");
        let m = asked(modes);
        assert_eq!(adjtimex(&m, ASK), fail(EPERM), "{modes:#x}");
        assert!(m.0.borrow()[4..].iter().all(|b| *b == 0xAA), "nothing written");
    }
    let m = asked(0xa001);
    assert_eq!(adjtimex(&m, ASK), TIME_ERROR);
    assert_eq!((m.0.borrow()[..4].to_vec(), long(&m, 8)), (0xa001u32.to_le_bytes().to_vec(), 0));
}

#[test]
fn a_struct_out_of_reach_is_efault() {
    let m = asked(0);
    assert_eq!(adjtimex(&m, [AT + 8, AT, 0, 0, 0, 0]), fail(EFAULT), "cut short");
    assert_eq!(adjtimex(&m, [0, AT, 0, 0, 0, 0]), fail(EFAULT));
    assert_eq!(adjtimex(&Mem(RefCell::new(vec![0; TIMEX_LEN]), false), ASK), fail(EFAULT));
    assert_eq!(clock_adjtime(&m, [0, 0, AT, 0, 0, 0]), fail(EFAULT), "read before the clock");
    assert_eq!(clock_adjtime(&m, [99, 0, AT, 0, 0, 0]), fail(EFAULT));
}

#[test]
fn clock_adjtime_serves_the_wall_clock_alone() {
    set_now(0, 2000);
    let m = asked(0);
    let on = |m: &Mem, clock: i32| clock_adjtime(m, [clock as u32 as u64, AT, 9, 9, 9, 9]);
    assert_eq!(on(&m, 0), TIME_ERROR);
    assert_eq!(long(&m, 72), 2);
    assert_eq!(on(&asked(1), 0), fail(EPERM));
    for clock in [1, 2, 3, 4, 5, 6, 7, 8, 9, 11] {
        assert_eq!(on(&asked(0), clock), fail(ENOTSUP), "clock {clock} is there, not adjustable");
    }
    for clock in [10, 12, 13, i32::MAX] {
        assert_eq!(on(&asked(0), clock), fail(EINVAL), "clock {clock} names no clock");
    }
    /* Below zero: the CPU time of pid 1 and of thread 1, then descriptors 1 and 0. */
    assert_eq!((on(&asked(0), -14), on(&asked(0), -10)), (fail(ENOTSUP), fail(ENOTSUP)));
    assert_eq!((on(&asked(0), -13), on(&asked(0), -5)), (fail(EINVAL), fail(EINVAL)));
}
