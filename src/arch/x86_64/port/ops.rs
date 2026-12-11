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

//! Re-exports the port operations: single reads and writes with
//! `io_delay`, delayed `_p` variants, and string I/O.

pub use super::ops_basic::{inb, inl, inw, io_delay, io_delay_n, outb, outl, outw};
pub use super::ops_paused::{inb_p, inw_p, outb_p, outw_p};
pub use super::ops_string::{insb, insl, insw, outsb, outsl, outsw};
