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

//! DNS limits and codes: 255-byte names, 63-byte labels, the pointer bits, A,
//! AAAA and class IN.

pub const NAME_MAX: usize = 255;
pub const LABEL_MAX: usize = 63;
pub const POINTER_MASK: u8 = 0xC0;

pub const TYPE_A: u16 = 1;
pub const TYPE_AAAA: u16 = 28;

pub const CLASS_IN: u16 = 1;
