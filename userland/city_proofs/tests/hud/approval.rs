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

//! A yes to a sealed suite is taken only while its name stands whole on
//! screen; a refusal is taken at any time.

use crate::city::hud::approvals::{named, takes};

/// No frame of these tests has a suite waiting, so none was named whole.
#[test]
fn a_refusal_is_always_taken_and_a_yes_only_for_a_suite_named_whole() {
    assert!(takes(false), "N cannot refuse");
    assert!(!named() && !takes(true), "Y is taken for a suite not named whole");
}
