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

//! Who a key press goes to.
//!
//! `focused` is the window manager's answer: the process whose window has
//! focus, 0 when no window has it (the last one closed or was minimised).
//! With no window focused the keys go to the desktop shell, as a press on
//! no window does: a minimised terminal used to keep taking what was typed
//! with nothing on screen showing it. A question it did not answer has no
//! target here: the key is held (state/focus_hold.rs), never sent to the
//! window an older answer named.

pub fn press_target(focused: u32, shell_pid: u32) -> u32 {
    match focused {
        0 => shell_pid,
        pid => pid,
    }
}
