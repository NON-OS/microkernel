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

//! The line Setup says on the console as each screen comes up, so a walk of
//! the screens reads which one is shown without reading the picture. It
//! names the screen and its place, never an answer given on it.

use alloc::vec::Vec;

use super::order::DONE;

/// Each screen's name, in screen order (order.rs).
pub const SCREEN_NAMES: [&str; DONE as usize] = [
    "keyboard",
    "time zone",
    "name",
    "host",
    "lock",
    "mode",
    "network",
    "route",
    "privacy",
    "appearance",
    "qwen",
    "apps",
    "local software",
    "review",
];

/// "[SETUP] screen <n> of 14: <name>" for screen `step`, none past the last.
pub fn line(step: u8) -> Option<Vec<u8>> {
    let name = SCREEN_NAMES.get(usize::from(step))?;
    let said = alloc::format!("[SETUP] screen {} of {}: {}\n", u32::from(step) + 1, DONE, name);
    Some(said.into_bytes())
}
