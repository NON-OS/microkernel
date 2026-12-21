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

//! The legacy registers: 8-, 16- and 32-bit reads and writes, through a
//! memory window or I/O ports, whichever the device's BAR is.

mod io;
mod mmio;
mod pio;
mod pio_read;
mod pio_write;
mod r16;
mod r32;
mod r8;
mod regs_type;
mod w16;
mod w32;
mod w8;

pub use regs_type::Regs;
