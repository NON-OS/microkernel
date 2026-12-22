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

//! The thermal word's layout, as the kernel reads it
//! (`broker::acpi::platform_event`): the hottest zone in tenths of a
//! kelvin in the low 16 bits, and a bit for each kind of trip point any
//! zone has reached.

pub const TENTHS_K_MASK: u64 = 0xFFFF;
pub const PASSIVE: u64 = 1 << 16;
pub const HOT: u64 = 1 << 17;
pub const CRITICAL: u64 = 1 << 18;
