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

//! The enable and disable waits: after writing CC.EN the driver polls CSTS
//! until RDY follows, for as long as CAP.TO (in 500 ms units) allows. CAP and
//! CSTS are the controller's to report, so the proofs run the driver's own
//! loop against scripted controllers on a scripted clock: a fatal status, an
//! all-ones read (a device pulled from the bus) and a register that never
//! flips all end the wait with an error, in bounded time, and never as a
//! success, whatever CAP.TO says.

use crate::admin::{ready_timeout_ms, READY_FLOOR_MS};
use crate::constants::{CSTS_CFS, CSTS_RDY};
use crate::error::NvmeError;
use crate::ready_rig::{cap_with_to, run, EDGE_TO, SPEC_CEILING_MS};

#[test]
fn the_timeout_is_cap_to_and_never_under_the_floor_or_over_the_spec() {
    let mut s = 0x6a09_e667_f3bc_c909u64;
    for to in 0..=255u8 {
        for _ in 0..64 {
            s ^= s << 13;
            s ^= s >> 7;
            s ^= s << 17;
            let t = ready_timeout_ms(cap_with_to(s, to));
            assert_eq!(t, (to as u64 * 500).max(READY_FLOOR_MS), "CAP.TO {to}");
            assert!((READY_FLOOR_MS..=SPEC_CEILING_MS).contains(&t));
        }
    }
}

#[test]
fn a_fatal_status_ends_the_enable_wait_at_the_first_read() {
    for to in EDGE_TO {
        for csts in [CSTS_CFS, CSTS_CFS | CSTS_RDY, CSTS_CFS | 0xffff_0000] {
            let r = run(cap_with_to(0, to), true, 1, |_| csts);
            assert!(
                matches!(r.result, Err(NvmeError::UnsupportedController)),
                "CSTS {csts:#x} waiting for RDY=1, CAP.TO {to}"
            );
            assert_eq!(r.reads, 1);
        }
    }
}

/*
 * Clearing CC.EN is the reset that clears CFS. The disable wait refused a
 * controller at its first read of CFS, so one that firmware or an earlier
 * boot left fatal was never reset and never served.
 */
#[test]
fn the_disable_wait_resets_a_fatal_controller_and_waits_for_cfs_to_clear() {
    for to in EDGE_TO {
        let r = run(cap_with_to(0, to), false, 1, |n| if n < 5 { CSTS_CFS | CSTS_RDY } else { 0 });
        assert!(r.result.is_ok(), "the reset cleared CFS and RDY, CAP.TO {to}");
        let r = run(cap_with_to(0, to), false, 1, |_| CSTS_CFS);
        assert!(
            matches!(r.result, Err(NvmeError::ControllerFatal)),
            "CFS that never clears is waited out and named fatal, not slow, CAP.TO {to}"
        );
        assert!(r.elapsed_ms >= ready_timeout_ms(cap_with_to(0, to)));
    }
}
