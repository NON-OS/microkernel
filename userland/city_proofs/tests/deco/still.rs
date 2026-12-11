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

//! Z, in every mode, holds the decoration of the City still whatever Motion says
//! (the --motion of the gate off presses it), and the decorative clock then does
//! not move; without Z the decoration moves as Motion says.

#[path = "../../../capsule_city/src/city/mode.rs"]
mod mode;

use mode::{on_key, Action, Mode};

use super::deco::{advance, moving};

#[test]
fn z_stills_the_decoration_in_every_mode() {
    for m in [Mode::Watch, Mode::Command, Mode::Spectate, Mode::Street] {
        assert_eq!(on_key(m, u32::from('z')), Action::Still, "{m:?}");
        assert_eq!(on_key(m, u32::from('Z')), Action::Still, "{m:?}");
    }
    assert!(!moving(true), "Z left the decoration moving");
    assert_eq!(moving(false), nonos_toolkit::animation::enabled(), "Motion is not followed");
    let held = (0..100).fold(640, |d, _| advance(d, moving(true)));
    assert_eq!(held, 640, "the decorative clock moved while held still");
}
