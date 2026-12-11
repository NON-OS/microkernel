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

//! Why a thread stack could not be made or given back.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ThreadStackError {
    /// The window was never built.
    NoWindow,
    /// Every thread slot is taken.
    NoSlot,
    /// The frame allocator had no frame, or one outside the direct map.
    NoFrame,
    /// The top handed back is not one this file handed out.
    NotOurs,
}

impl ThreadStackError {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::NoWindow => "no stack window",
            Self::NoSlot => "no free thread stack slot",
            Self::NoFrame => "no frame for a thread stack",
            Self::NotOurs => "not a thread stack in the window",
        }
    }
}
