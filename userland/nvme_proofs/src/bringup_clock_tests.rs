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

//! Waits on a clock that fails end instead of spinning and spend their
//! budget, and a 64-bit register moves as two dwords, low first.

use crate::admin::wait_ready;
use crate::budget::Budget;
use crate::constants::CSTS_RDY;
use crate::error::NvmeError;
use crate::lo_hi::{join_lo_hi, split_lo_hi};
use core::cell::Cell;

#[test]
fn a_clock_that_fails_ends_the_ready_wait_instead_of_spinning() {
    for want in [true, false] {
        for fail_at in [1u64, 2, 3, 1000] {
            let reads = Cell::new(0u64);
            let r = wait_ready(
                20u64 << 24,
                want,
                || if want { 0 } else { CSTS_RDY },
                || {
                    reads.set(reads.get() + 1);
                    assert!(reads.get() < 10_000_000, "the wait did not end");
                    if reads.get() >= fail_at {
                        None
                    } else {
                        Some(reads.get())
                    }
                },
            );
            assert!(matches!(r, Err(NvmeError::ClockFailed)), "RDY={want}, lost at {fail_at}");
            assert_eq!(reads.get(), fail_at);
        }
    }
}

#[test]
fn a_budget_on_a_failed_clock_is_spent() {
    let b = Budget::begin(Some(1_000), 5_000);
    assert!(!b.spent(Some(1_000)));
    assert!(!b.spent(Some(5_999)));
    assert!(b.spent(Some(6_000)));
    assert!(!b.spent(Some(10)), "a clock that went back is no time passed");
    assert!(b.spent(None), "a failed read mid wait");
    let started_blind = Budget::begin(None, 5_000);
    for now in [None, Some(0), Some(1), Some(u64::MAX)] {
        assert!(started_blind.spent(now), "a wait begun on a failed read");
    }
    assert!(!Budget::begin(Some(u64::MAX), 1).spent(Some(u64::MAX)));
    assert!(Budget::begin(Some(0), 0).spent(Some(0)));
}

#[test]
fn a_64_bit_register_moves_low_dword_first_and_round_trips() {
    assert_eq!(split_lo_hi(0x0123_4567_89ab_cdef), (0x89ab_cdef, 0x0123_4567));
    assert_eq!(join_lo_hi(0x89ab_cdef, 0x0123_4567), 0x0123_4567_89ab_cdef);
    let mut s = 0xdead_beef_cafe_f00du64;
    for _ in 0..100_000 {
        s ^= s << 13;
        s ^= s >> 7;
        s ^= s << 17;
        let (lo, hi) = split_lo_hi(s);
        assert_eq!(join_lo_hi(lo, hi), s);
        assert_eq!(lo as u64, s & 0xffff_ffff);
    }
    // An ASQ in the low 4 GiB writes a zero high dword.
    assert_eq!(split_lo_hi(0x7fff_f000), (0x7fff_f000, 0));
}
