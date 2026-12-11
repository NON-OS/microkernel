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

//! The two buttons of each prompt as the shared `Dialog` draws them, left to
//! right: the one that acts, then the one that leaves things as they are.
//! A press on the first answers Act, so it is index 0 of the hit of the dialog.

use nonos_toolkit::widgets::Kind;

/// The buttons of a prompt, as a label and a kind each.
pub type Buttons = [(&'static str, Kind); 2];

/// The app and package consents.
pub const APPROVE: Buttons = [("Approve", Kind::Primary), ("Cancel", Kind::Secondary)];

/// The trust prompt for a developer key.
pub const TRUST: Buttons = [("Trust", Kind::Primary), ("Not now", Kind::Secondary)];

/// The prompt to stop trusting a developer key.
pub const UNTRUST: Buttons = [("Stop trusting", Kind::Primary), ("Keep", Kind::Secondary)];

pub const REVIEW: Buttons = [("Post", Kind::Primary), ("Cancel", Kind::Secondary)];

/// The offer of the live session to install NONOS.
pub const INSTALL: Buttons = [("Install NONOS", Kind::Primary), ("Not now", Kind::Secondary)];

/// A desktop Delete: the button that loses the item is a `Danger` one, so
/// it does not read as the safe one.
pub const DELETE: Buttons = [("Delete", Kind::Danger), ("Cancel", Kind::Secondary)];

/// The secure attention prompt: hide the screen, or go back.
pub const HIDE: Buttons = [("Hide screen", Kind::Primary), ("Back", Kind::Secondary)];

/// Power off: the button that ends the session is a `Danger` one.
pub const POWER_OFF: Buttons = [("Power Off", Kind::Danger), ("Cancel", Kind::Secondary)];

/// Whether the prompt with `set` arms its `Danger` button, filling it with
/// `danger`: a Delete and a Power Off do, as asking is the second step
/// of the one chosen from a menu.
pub fn armed(set: &Buttons) -> bool {
    *set == DELETE || *set == POWER_OFF
}
