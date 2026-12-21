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

//! The palette's fixed actions: each thing the window's own controls do is
//! one row, under its own label, so all of it is reachable from the keyboard.

use crate::palette::actions::ACTIONS;
use crate::palette::entry::Action;

#[test]
fn every_window_action_is_one_row_with_a_label_and_hint() {
    let want = [
        Action::NewSession,
        Action::AddProject,
        Action::ToggleMonitor,
        Action::ChangeTheme,
        Action::WorldLook,
        Action::Split,
    ];
    for a in want {
        assert_eq!(ACTIONS.iter().filter(|r| r.2 == a).count(), 1, "{a:?}");
    }
    for (i, (label, hint, _)) in ACTIONS.iter().enumerate() {
        assert!(!label.is_empty() && !hint.is_empty(), "row {i}");
        assert!(ACTIONS[..i].iter().all(|r| r.0 != *label), "{label} twice");
    }
}
