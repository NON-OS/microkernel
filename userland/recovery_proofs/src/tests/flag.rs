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

//! The flag word between the two: each profile bit means the same on both
//! sides, each mode the loader hands over is read back as the profile of its
//! name, and the Recovery profile runs no network and skips setup.

use crate::boot::handoff::api::query::leave;
use crate::boot::handoff::types::flags as kernel;
use crate::boot::handoff::{boot_profile, BootProfile};
use crate::handoff::types::flags as loader;
use crate::menu::SecurityMode;

const MODES: [SecurityMode; 6] = [
    SecurityMode::Development,
    SecurityMode::Standard,
    SecurityMode::Hardened,
    SecurityMode::SafeMode,
    SecurityMode::NetworkIsolated,
    SecurityMode::Recovery,
];

#[test]
fn every_profile_bit_is_the_same_bit_on_both_sides() {
    let l = [loader::PROFILE_HARDENED, loader::PROFILE_SAFE, loader::PROFILE_AIR_GAPPED];
    let k = [kernel::PROFILE_HARDENED, kernel::PROFILE_SAFE, kernel::PROFILE_AIR_GAPPED];
    assert_eq!(l, k);
    assert_eq!(loader::PROFILE_RECOVERY, kernel::PROFILE_RECOVERY);
}

#[test]
fn every_mode_is_read_back_as_the_profile_of_its_name() {
    for mode in MODES {
        leave(Some(mode.handoff_flag()));
        let want = match mode {
            SecurityMode::Development => "Standard",
            other => other.label(),
        };
        assert_eq!(boot_profile().name(), want, "{mode:?}");
    }
}

#[test]
fn a_word_with_the_recovery_bit_is_recovery_whatever_else_it_holds() {
    let others = [kernel::PROFILE_HARDENED, kernel::PROFILE_SAFE, kernel::PROFILE_AIR_GAPPED];
    let rest = kernel::WX | kernel::SECURE_BOOT | kernel::INSTALL_REQUESTED;
    for set in 0..8u32 {
        let mut word = kernel::PROFILE_RECOVERY | rest;
        for (i, bit) in others.iter().enumerate() {
            word |= if set & (1 << i) != 0 { *bit } else { 0 };
        }
        leave(Some(word));
        assert_eq!(boot_profile(), BootProfile::Recovery, "{word:#x}");
    }
}

#[test]
fn no_handoff_is_standard() {
    leave(None);
    assert_eq!(boot_profile(), BootProfile::Standard);
}

#[test]
fn recovery_runs_no_network_skips_setup_and_keeps_its_apps() {
    let r = BootProfile::Recovery;
    assert_eq!((r.network(), r.skips_setup(), r.minimal()), (false, true, false));
    for p in [BootProfile::Standard, BootProfile::Hardened, BootProfile::Safe] {
        assert!(!p.skips_setup(), "{p:?} skips setup");
    }
}
