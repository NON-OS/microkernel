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

//! CR0 write-protect constants: the `CR0_WP` bit and its enable and disable
//! masks.

pub const CR0_WP: u64 = 1 << 16;
pub const CR0_WP_ENABLE_MASK: u32 = 0x10000;
pub const CR0_WP_DISABLE_MASK: u32 = 0xFFFE_FFFF;
