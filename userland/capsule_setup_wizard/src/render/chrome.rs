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

//! The rail and the keys as setup has them.

pub use nonos_brand::screen::chrome::{keys, Key};

use super::canvas::Canvas;
use crate::server::order::{phase, PHASE_NAMES};

/// The keys of a screen where Enter and Escape are all there is.
pub const PLAIN: &[Key] = &[("Enter", "Next"), ("Esc", "Back")];
/// The keys of a screen that is one list.
pub const LIST: &[Key] = &[("\u{2191}\u{2193}", "Choose"), ("Enter", "Next"), ("Esc", "Back")];

/// The six phases, the one `step` belongs to lit.
pub fn rail(cv: &mut Canvas, step: u8) {
    nonos_brand::screen::chrome::rail(cv, PHASE_NAMES, phase(step));
}

/// Where Escape leads: back a step, or to the review an edit came from.
pub fn escape<'a>(key: Key<'a>, editing: bool) -> Key<'a> {
    match key {
        ("Esc", "Back") if editing => ("Esc", "Review"),
        _ => key,
    }
}
