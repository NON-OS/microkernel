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

//! Policy push value kinds: bool, i8, string and bump, and the 63-byte
//! string limit.

pub(super) const KIND_BOOL: u32 = 1;
pub(super) const KIND_I8: u32 = 2;
pub(super) const KIND_STR: u32 = 3;
/// No value: the field names something that happened (`sys::policy::bump`).
pub(super) const KIND_BUMP: u32 = 4;
pub(super) const STR_MAX: usize = 63;
