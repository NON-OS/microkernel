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

//! A rollback floor that was not raised to the booting kernel's index
//! (NKA-2026-006). A boot path no approval covers holds the floor on every
//! profile; an approved raise the TPM refused stops Hardened and Air-Gapped
//! and warns on the rest; a raise needs a TPM that a profile may require.

use crate::menu::types::SecurityMode::{self, *};
use crate::security::anti_rollback::{raise_rule, Raise};

const EVERY_MODE: [SecurityMode; 6] =
    [Development, Standard, Hardened, SafeMode, NetworkIsolated, Recovery];

fn strict(mode: SecurityMode) -> bool {
    matches!(mode, Hardened | NetworkIsolated)
}

#[test]
fn a_raised_floor_is_the_end_of_it_on_every_profile() {
    for mode in EVERY_MODE {
        for (covered, tpm) in [(false, false), (false, true), (true, false), (true, true)] {
            assert_eq!(raise_rule(true, covered, tpm, mode.requires_tpm()), Raise::Raised, "{mode:?}");
        }
    }
}

#[test]
fn an_unapproved_boot_path_holds_the_floor_on_every_profile() {
    for mode in EVERY_MODE {
        assert_eq!(raise_rule(false, false, true, mode.requires_tpm()), Raise::HeldUnapproved, "{mode:?}");
    }
}

#[test]
fn an_approved_raise_the_tpm_refused_stops_hardened_and_air_gapped() {
    for mode in EVERY_MODE {
        let want = if strict(mode) { Raise::Stop } else { Raise::Warn };
        assert_eq!(raise_rule(false, true, true, mode.requires_tpm()), want, "{mode:?}");
    }
}

#[test]
fn without_a_tpm_a_profile_that_requires_one_stops() {
    for mode in EVERY_MODE {
        let want = if strict(mode) { Raise::Stop } else { Raise::Quiet };
        for covered in [false, true] {
            assert_eq!(raise_rule(false, covered, false, mode.requires_tpm()), want, "{mode:?}");
        }
    }
}
