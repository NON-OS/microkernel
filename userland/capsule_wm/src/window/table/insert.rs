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

//! Placing a window in the table: refused when its owner already has one of
//! that id, holds its share, or the table is full.

use crate::window::Window;

use super::types::PER_OWNER;
use super::WindowTable;

/// A window the table would not take. Window open answers every refusal
/// (a duplicate, past the owner's share, a full table) with E_NOMEM, so
/// the reason is not kept.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Refused;

impl WindowTable {
    pub fn insert(&mut self, window: Window) -> Result<(), Refused> {
        if self.find(window.owner_pid, window.window_id).is_some() {
            return Err(Refused);
        }
        if self.held_by(window.owner_pid) >= PER_OWNER {
            return Err(Refused);
        }
        for slot in self.entries.iter_mut() {
            if !slot.in_use {
                *slot = window;
                return Ok(());
            }
        }
        Err(Refused)
    }
}
