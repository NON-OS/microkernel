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

//! The Hardened saved settings ask for (setup/raise.rs): it raises a
//! Standard boot until a person decides in setup, and never lowers a mode.

use crate::menu::SecurityMode::{self, *};
use crate::setup::raise::raised;

const EVERY_MODE: [SecurityMode; 6] =
    [Development, Standard, Hardened, SafeMode, NetworkIsolated, Recovery];

#[test]
fn saved_hardened_raises_a_standard_boot() {
    assert_eq!(raised(Standard, true, false), Hardened);
}

#[test]
fn a_person_deciding_in_setup_keeps_standard() {
    assert_eq!(raised(Standard, true, true), Standard);
}

#[test]
fn settings_that_ask_for_nothing_leave_every_mode() {
    for mode in EVERY_MODE {
        for asked in [false, true] {
            assert_eq!(raised(mode, false, asked), mode, "{mode:?}");
        }
    }
}

#[test]
fn a_mode_chosen_at_the_menu_is_never_replaced() {
    for mode in EVERY_MODE.into_iter().filter(|m| *m != Standard) {
        for (hardened, asked) in [(false, false), (false, true), (true, false), (true, true)] {
            assert_eq!(raised(mode, hardened, asked), mode, "{mode:?}");
        }
    }
}
