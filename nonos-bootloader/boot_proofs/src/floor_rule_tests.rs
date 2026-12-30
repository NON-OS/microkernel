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

//! The rollback floor by profile (REVIEW R8) and the floor shadow
//! (NKA-2026-006): a readable TPM floor, raised to the shadow, holds every
//! profile; without one, Hardened and Air-Gapped refuse to boot, and every
//! other profile is held to the shadow when there is one, or boots with the
//! protection shown off.

use crate::menu::types::SecurityMode::{self, *};
use crate::security::anti_rollback::{disk_alone, floor_rule, Floor};

const EVERY_MODE: [SecurityMode; 6] =
    [Development, Standard, Hardened, SafeMode, NetworkIsolated, Recovery];

#[test]
fn a_readable_tpm_floor_raised_to_the_shadow_holds_every_profile() {
    for mode in EVERY_MODE {
        for f in [0, 1, 7, u64::MAX] {
            assert_eq!(floor_rule(Some(f), None, mode.requires_tpm()), Floor::Held(f), "{mode:?}");
            assert_eq!(
                floor_rule(Some(f), Some(0), mode.requires_tpm()),
                Floor::Held(f),
                "{mode:?}"
            );
        }
        assert_eq!(floor_rule(Some(0), Some(5), mode.requires_tpm()), Floor::Held(5), "{mode:?}");
        assert_eq!(floor_rule(Some(9), Some(5), mode.requires_tpm()), Floor::Held(9), "{mode:?}");
    }
}

#[test]
fn without_a_tpm_floor_hardened_and_air_gapped_refuse_and_the_rest_take_the_shadow() {
    for mode in EVERY_MODE {
        let (bare, shadowed) = match mode {
            Hardened | NetworkIsolated => (Floor::Refuse, Floor::Refuse),
            _ => (Floor::Unprotected, Floor::ShadowOnly(5)),
        };
        assert_eq!(floor_rule(None, None, mode.requires_tpm()), bare, "{mode:?}");
        assert_eq!(floor_rule(None, Some(5), mode.requires_tpm()), shadowed, "{mode:?}");
    }
}

/// A floor of the disk alone is one a writer of the disk can take away: the
/// check screen shows it and does not count it as passed.
#[test]
fn a_floor_the_disk_alone_holds_is_no_check_passed() {
    for (tpm, shadow, alone) in [
        (None, Some(0), true),
        (None, Some(5), true),
        (Some(0), Some(5), true),
        (Some(0), Some(0), false),
        (Some(3), Some(5), false),
        (Some(3), None, false),
        (None, None, false),
    ] {
        assert_eq!(disk_alone(tpm, shadow), alone, "{tpm:?} {shadow:?}");
    }
    let source = include_str!("../../src/boot/crypto/rollback/floor.rs");
    let held = source.split("fn held(").nth(1).unwrap();
    let unchecked = "if index < floor || disk {\n        crate::display::StageStatus::Unchecked";
    let said = include_str!("../../src/display/boot/ledger/said.rs");
    assert!(held.contains(unchecked) && held.contains("version_seen(index, floor, disk)"));
    assert!(said.contains("if disk { b\", disk only\""));
    // The serial console prints the value as the line settles.
    let off = source.split("Floor::Unprotected =>").nth(1).unwrap();
    assert!(off.find("live::note(") < off.find("live::event("));
}
