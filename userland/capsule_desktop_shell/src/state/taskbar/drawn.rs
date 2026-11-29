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

//! Whether the dock owes the screen a show or hide: shown or hidden by its
//! rule (dock_rule.rs) since it was last drawn. With no dock there is never
//! one owed, and nothing to settle once a frame is drawn.

use super::types::TaskbarState;

/// The dock shown or hidden since it was drawn: the next frame is owed whole.
#[cfg(feature = "desktop-dock")]
pub fn dock_owed(state: &TaskbarState) -> bool {
    state.drawn != state.visible
}

#[cfg(not(feature = "desktop-dock"))]
pub fn dock_owed(_state: &TaskbarState) -> bool {
    false
}

/// A whole frame was drawn: the dock on screen is as its rule has it.
#[cfg(feature = "desktop-dock")]
pub fn settle_drawn(state: &mut TaskbarState) {
    state.drawn = state.visible;
}

#[cfg(not(feature = "desktop-dock"))]
pub fn settle_drawn(_state: &mut TaskbarState) {}
