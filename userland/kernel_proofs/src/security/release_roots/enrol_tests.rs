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

//! Who may be asked to enrol a release root (release_rule.rs).

use super::release_rule::{may_enrol, Refusal, APP_SLOT, MAX_ROOTS, RELEASE_EPOCH};

const CEILING: u64 = 1 | 1 << 3 | 1 << 4 | 1 << 6;
const ROOT: [u8; 32] = [7; 32];

#[test]
fn the_table_holds_sixteen_the_app_is_at_slot_zero_and_the_epoch_is_one() {
    assert_eq!(MAX_ROOTS, 16);
    assert_eq!(APP_SLOT, 0);
    assert_eq!(RELEASE_EPOCH, 1);
}

#[test]
fn a_root_inside_the_ceiling_at_slot_zero_may_be_asked() {
    for caps in 0..=CEILING {
        if caps & !CEILING == 0 {
            assert_eq!(may_enrol(Some(0), caps, CEILING, &ROOT, false, false), Ok(()));
        }
    }
}

#[test]
fn caps_past_the_ceiling_refuse_before_anything_else() {
    for bit in (0..64).map(|b| 1u64 << b).filter(|b| b & CEILING == 0) {
        // Even a malformed slot, a zero root, a held root or a full table
        // answers the ceiling first: nothing of such an ask is shown.
        for (slot, root, taken, full) in [
            (Some(0), ROOT, false, false),
            (None, [0; 32], true, true),
            (Some(3), ROOT, true, false),
        ] {
            let got = may_enrol(slot, CEILING | bit, CEILING, &root, taken, full);
            assert_eq!(got, Err(Refusal::BeyondCeiling), "bit {bit:#x}");
        }
    }
}

#[test]
fn only_the_app_slot_names_a_program() {
    for slot in [None, Some(1), Some(2), Some(255)] {
        assert_eq!(may_enrol(slot, 1, CEILING, &ROOT, false, false), Err(Refusal::NotAppSlot));
    }
}

#[test]
fn a_zero_root_a_held_root_and_a_full_table_refuse() {
    assert_eq!(may_enrol(Some(0), 1, CEILING, &[0; 32], false, false), Err(Refusal::EmptyRoot));
    assert_eq!(may_enrol(Some(0), 1, CEILING, &ROOT, true, false), Err(Refusal::Taken));
    assert_eq!(may_enrol(Some(0), 1, CEILING, &ROOT, false, true), Err(Refusal::Full));
    // A root already held is told apart from a full table.
    assert_eq!(may_enrol(Some(0), 1, CEILING, &ROOT, true, true), Err(Refusal::Taken));
}
