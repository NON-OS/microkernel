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

//! The RAM volume of a live boot, never on here: the volume under test is
//! the one a power cut can reach, on a disk.

pub fn on() -> bool {
    false
}

pub fn room() -> bool {
    true
}

/// Any non-zero stride: with the RAM volume off, BlockFS never asks for room.
pub const ROOM_EVERY: u64 = 4096;
