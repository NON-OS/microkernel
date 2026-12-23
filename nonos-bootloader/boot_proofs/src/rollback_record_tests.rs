// NØNOS Operating System
// Copyright (C) 2026 NØNOS Contributors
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

//! The rollback record a loader writes, read back by the rule of the kernel
//! (src/boot/handoff/types/rollback_rule.rs), for every way a boot is held.

#[path = "../../src/boot/crypto/rollback/held.rs"]
mod held;
#[path = "../../../src/boot/handoff/types/rollback.rs"]
pub mod rollback;
#[path = "../../../src/boot/handoff/types/rollback_rule.rs"]
pub mod rollback_rule;

use crate::handoff::types::rollback::{rollback_module, HeldTo, RollbackRecord};
use crate::security::anti_rollback::{disk_alone, floor_rule};
use held::held_to;
use rollback_rule::{read, RollbackFacts};

/// What the kernel reads from the module the loader hands over.
fn read_back(record: RollbackRecord) -> RollbackFacts {
    let m = rollback_module(Some(record));
    assert_eq!((m.kind, m.size), (rollback::MODULE_KIND_ROLLBACK, rollback::ROLLBACK_LEN as u64));
    // SAFETY: the module is the record the call just leaked, `size` bytes long.
    let bytes = unsafe { core::slice::from_raw_parts(m.base as *const u8, m.size as usize) };
    read(bytes).expect("a record the kernel takes")
}

#[test]
fn the_floor_and_its_place_reach_the_kernel() {
    for (tpm, shadow, floor, state) in [
        (Some(4), None, 4, 2),
        (Some(4), Some(6), 6, 2),
        (Some(7), Some(6), 7, 2),
        (Some(0), None, 0, 2),
        (Some(0), Some(6), 6, 1),
        (None, Some(6), 6, 1),
        (None, None, 0, 0),
    ] {
        let held = held_to(floor_rule(tpm, shadow, false), disk_alone(tpm, shadow));
        let got = read_back(RollbackRecord::new(9, held, 3, Some(true)));
        let want = RollbackFacts { index: 9, floor, state, scheme: 3, key_class: 1 };
        assert_eq!(got, want, "{tpm:?} {shadow:?}");
    }
}

#[test]
fn a_profile_that_refuses_reports_no_floor() {
    assert_eq!(held_to(floor_rule(None, Some(6), true), true), HeldTo::default());
    assert_eq!(HeldTo::default(), HeldTo { floor: 0, state: 0 });
}

#[test]
fn the_key_class_is_said_only_of_a_signature_that_passed() {
    let class = |scheme, release| {
        read_back(RollbackRecord::new(9, HeldTo::default(), scheme, release)).key_class
    };
    for scheme in 1..=3 {
        assert_eq!(class(scheme, Some(true)), 1);
        assert_eq!(class(scheme, Some(false)), 2);
        assert_eq!(class(scheme, None), 0);
    }
    for release in [Some(true), Some(false), None] {
        assert_eq!(class(0, release), 0);
    }
}

#[test]
fn an_image_with_no_index_hands_over_no_record() {
    let m = rollback_module(None);
    assert_eq!((m.base, m.size, m.kind), (0, 0, 0));
}

/// Each scheme bit is set where that signature passed, and nowhere else.
#[test]
fn the_scheme_is_set_by_the_check_of_each_signature() {
    let ed = include_str!("../../src/kernel_verify/signature_passed.rs");
    let pq = include_str!("../../src/kernel_verify/signature_hybrid.rs");
    assert!(ed.contains("result.scheme |= ROLLBACK_SCHEME_ED25519;"));
    assert!(pq.contains("if pq_ok {\n        result.scheme |= ROLLBACK_SCHEME_MLDSA65;\n    }"));
    assert_eq!(ed.matches("result.scheme").count() + pq.matches("result.scheme").count(), 2);
    let run = include_str!("../../src/boot/crypto/run.rs");
    assert!(run.contains("result.held = check_rollback("));
}
