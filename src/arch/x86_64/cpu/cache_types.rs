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

//! `CacheInfo`: the cache description with per-level size, line size and
//! associativity.

#[derive(Debug, Clone, Copy, Default)]
pub struct CacheInfo {
    pub l1d_size: u32,
    pub l1d_line_size: u16,
    pub l1d_assoc: u16,
    pub l1i_size: u32,
    pub l1i_line_size: u16,
    pub l1i_assoc: u16,
    pub l2_size: u32,
    pub l2_line_size: u16,
    pub l2_assoc: u16,
    pub l3_size: u32,
    pub l3_line_size: u16,
    pub l3_assoc: u16,
    pub line_size: u16,
}
