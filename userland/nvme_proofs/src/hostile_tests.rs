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

//! A hostile controller, its registers: random CAP, CSTS and elapsed times run
//! through the decision of the ready wait, and random mapped windows through
//! the doorbell check, each held to an oracle written from the spec apart from
//! the driver. The ready loop, the completion ring, the identify pages and the
//! named edges are in the hostile_*_tests files beside this one.

use crate::admin::{ready_step, ready_timeout_ms, ReadyStep};
use crate::constants::{CSTS_CFS, CSTS_RDY};
use crate::doorbell_tests::info;
use crate::error::NvmeError;
use crate::hostile_rig::{Rng, ROUNDS};
use crate::ready_rig::SPEC_CEILING_MS;

fn spec_ready_ms(cap: u64) -> u64 {
    (((cap >> 24) & 0xff) * 500).max(5_000)
}

fn spec_doorbells_fit(cap: u64, mapped: u64) -> bool {
    let stride = (cap >> 32) & 0xf;
    0x1000 + 3 * (4u64 << stride) + 4 <= mapped
}

#[test]
fn hostile_registers_never_pass_a_wait_they_should_not() {
    let mut r = Rng(0x0bad_c0de_dead_beef);
    // Reached, waiting, fatal or gone, timed out.
    let mut seen = [0u64; 4];
    for _ in 0..ROUNDS {
        // Registers. Half the CSTS values are all ones or carry CFS.
        let cap = r.next();
        let csts = match r.below(4) {
            0 => u32::MAX,
            1 => r.next() as u32 | CSTS_CFS,
            _ => r.next() as u32 & !CSTS_CFS,
        };
        let want = r.chance(2);
        let elapsed = if r.chance(2) { r.below(140_000) } else { r.next() };
        let bound = ready_timeout_ms(cap);
        assert!(bound <= SPEC_CEILING_MS && bound == spec_ready_ms(cap));
        let fatal = csts & CSTS_CFS != 0;
        let gone = csts == u32::MAX;
        let short = fatal || (csts & CSTS_RDY != 0) != want;
        match ready_step(cap, csts, want, elapsed) {
            ReadyStep::Reached => {
                assert!(!fatal && (csts & CSTS_RDY != 0) == want);
                seen[0] += 1;
            }
            ReadyStep::Wait => {
                assert!(short && !(gone || (want && fatal)));
                assert!(elapsed < bound);
                seen[1] += 1;
            }
            ReadyStep::Failed(NvmeError::UnsupportedController) => {
                assert!(gone || (want && fatal));
                seen[2] += 1;
            }
            ReadyStep::Failed(NvmeError::ControllerTimeout) => {
                assert!(short && !fatal && !gone);
                assert!(elapsed >= bound);
                seen[3] += 1;
            }
            // Only the disable wait outlives a CFS, and only to its bound.
            ReadyStep::Failed(NvmeError::ControllerFatal) => {
                assert!(!want && fatal && !gone);
                assert!(elapsed >= bound);
                seen[3] += 1;
            }
            ReadyStep::Failed(e) => panic!("the ready wait failed with {e:?}"),
        }
        let mapped = if r.chance(2) { r.below(0x80) << 12 } else { r.next() };
        assert_eq!(info(cap).doorbells_fit(mapped), spec_doorbells_fit(cap, mapped));
    }
    // Every branch was reached often enough to mean something.
    for (i, n) in seen.iter().enumerate() {
        assert!(*n > ROUNDS / 100, "branch {i} reached only {n} times");
    }
}
