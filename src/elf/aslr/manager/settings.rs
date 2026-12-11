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

//! `AslrManager` constructors: `new` with stack, heap and executable
//! randomization on, `with_settings` per kind, and `disabled`; the
//! starting pool is one draw, zero if none answers.

use super::{entropy::draw, state::AslrManager};

impl AslrManager {
    pub fn new() -> Self {
        Self::with_settings(true, true, true)
    }
    pub fn with_settings(stack: bool, heap: bool, executable: bool) -> Self {
        Self {
            // Only a start: every offset mixes in a fresh draw, or is refused.
            entropy_pool: draw().unwrap_or(0),
            stack_randomization: stack,
            heap_randomization: heap,
            executable_randomization: executable,
        }
    }
    pub fn disabled() -> Self {
        Self {
            entropy_pool: 0,
            stack_randomization: false,
            heap_randomization: false,
            executable_randomization: false,
        }
    }
}

impl Default for AslrManager {
    fn default() -> Self {
        Self::new()
    }
}
