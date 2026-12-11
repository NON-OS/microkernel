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

//! The process asking for focus, as the process table of the kernel shows it
//! (server/handlers/focus_asker.rs reads it).

/// The longest process name the process table of the kernel carries.
pub const NAME_MAX: usize = 24;

/// The process asking for focus, as the process table of the kernel shows it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Asker {
    /// Its thread group; None for a pid the kernel no longer names.
    pub group: Option<u32>,
    /// When it started, on the clock of the process table.
    pub started_ms: Option<u64>,
    /// When the process table was read, on the same clock.
    pub now_ms: Option<u64>,
    /// The thread group of the process that started it.
    pub parent_group: Option<u32>,
    pub name: [u8; NAME_MAX],
    pub name_len: u8,
}

impl Asker {
    pub fn name(&self) -> &[u8] {
        &self.name[..usize::from(self.name_len).min(NAME_MAX)]
    }
}
