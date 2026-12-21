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
//! The ink of the duration beside a command block.
//! How long stepping into the console and back takes.
//!
//! The frame grows from the console's screen to the whole window, which is
//! the zoom a reader who asked for reduced motion asked not to see. With
//! motion off the step takes no time: the same place is reached, the shell
//! or the street, without the frame drawn on the way.

use nonos_toolkit::animation;

/// The step with motion on: it eases to rest in 280 ms.
pub const DOOR_MS: i64 = 280;

/// The step's length under the system's motion setting.
pub fn door_ms() -> i64 {
    if animation::enabled() {
        DOOR_MS
    } else {
        0
    }
}
