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

//! `input_diag`: the value of one input diagnostic counter slot, 0 when the
//! slot is out of range.

use core::sync::atomic::Ordering;

use super::ring::DIAG;

/// Value of a diagnostic counter slot (0 if out of range).
pub fn input_diag(slot: usize) -> u64 {
    DIAG.get(slot).map_or(0, |c| c.load(Ordering::Acquire))
}
