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

//! The real ready loop against a hostile controller that reports a fresh
//! random CSTS on every read, on a clock of random step: it ends on a CSTS
//! that allows it, or at its bound, never past it.

use core::cell::Cell;

use crate::admin::{ready_timeout_ms, wait_ready};
use crate::constants::{CSTS_CFS, CSTS_RDY};
use crate::error::NvmeError;
use crate::hostile_rig::{Rng, ROUNDS};

#[test]
fn the_ready_loop_ends_within_its_bound_on_any_csts() {
    let mut r = Rng(0x5eed_1005_0bad_f00d);
    for _ in 0..ROUNDS / 64 {
        let cap = r.next();
        let want = r.chance(2);
        let bound = ready_timeout_ms(cap);
        let tick = 1 + r.below(997);
        let seed = Cell::new(r.next() | 1);
        let last = Cell::new(0u32);
        let now = Cell::new(0u64);
        let reads = Cell::new(0u64);
        let result = wait_ready(
            cap,
            want,
            || {
                let mut s = Rng(seed.get());
                let v = s.next();
                seed.set(s.0);
                // Mostly plain "not there yet", now and then anything.
                let c = if v.is_multiple_of(50) {
                    (v >> 8) as u32
                } else {
                    ((v >> 8) as u32 & !3) | (!want as u32)
                };
                last.set(c);
                reads.set(reads.get() + 1);
                assert!(reads.get() < 10_000_000, "the ready wait did not end");
                c
            },
            || {
                let t = now.get();
                now.set(t + tick);
                Some(t)
            },
        );
        let c = last.get();
        match result {
            Ok(()) => assert!(c & CSTS_CFS == 0 && (c & CSTS_RDY != 0) == want),
            Err(NvmeError::UnsupportedController) => {
                assert!(c == u32::MAX || (want && c & CSTS_CFS != 0))
            }
            Err(NvmeError::ControllerTimeout) => assert!(now.get() >= bound),
            Err(NvmeError::ControllerFatal) => {
                assert!(!want && c & CSTS_CFS != 0 && now.get() >= bound)
            }
            Err(e) => panic!("the ready loop failed with {e:?}"),
        }
        assert!(now.get() <= bound + 2 * tick, "the ready loop ran past its bound");
    }
}
