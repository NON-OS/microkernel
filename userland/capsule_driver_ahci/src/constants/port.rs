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

//! The port count of an HBA and the kinds of device a port signature names.

pub const MAX_PORTS: usize = 32;

pub const PORT_KIND_NONE: u8 = 0;
pub const PORT_KIND_SATA: u8 = 1;
pub const PORT_KIND_ATAPI: u8 = 2;
pub const PORT_KIND_SEMB: u8 = 3;
pub const PORT_KIND_PM: u8 = 4;
pub const PORT_KIND_UNKNOWN: u8 = 255;
