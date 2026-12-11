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

//! The assembly entry points the Rust side links against: boot and secondary
//! CPU entry, and the address of the EL1 exception vector table.

mod secondary_start;
mod start;
mod vectors;

pub use secondary_start::{_aarch64_secondary_start, _aarch64_spin_table_start};
pub use start::_start;
pub use vectors::vectors_el1_addr;
