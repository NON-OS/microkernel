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
// Stepping into the console and back follows the system's motion setting:
// the frame's zoom runs its 280 ms with motion on and takes no time with it
// off. Its own binary, so setting motion races no other test.

#[path = "../../capsule_terminal/src/world/door_time.rs"]
mod door_time;

use door_time::{door_ms, DOOR_MS};
use nonos_toolkit::animation::set_enabled;

#[test]
fn the_step_into_the_console_takes_no_time_with_motion_off() {
    set_enabled(false);
    assert_eq!(door_ms(), 0);
    set_enabled(true);
    assert_eq!(door_ms(), DOOR_MS);
    assert_eq!(DOOR_MS, 280);
}
