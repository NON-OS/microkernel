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

//! The steps on the rail. Setup stands first, and done, only when it left
//! answers for the install to carry. Those from the plan on are named
//! for what they do to the disk.

use alloc::vec::Vec;

use crate::install::full::setup_kept;
use crate::install::state::State;

/// The names, and which of them is the current one.
pub fn steps(state: &State) -> (Vec<&'static str>, usize) {
    let [plan, write, end] = if state.removing() {
        ["Remove", "Clear", "Removed"]
    } else if state.on_update_row() {
        ["Update", "Write and check", "Updated"]
    } else {
        ["Erase", "Write and check", "Installed"]
    };
    let mut names = Vec::new();
    if setup_kept() {
        names.push("First-boot setup");
    }
    let current = names.len() + usize::from(state.screen.step()) - 1;
    names.extend(["This computer", "Disk", plan, write, end]);
    (names, current)
}
