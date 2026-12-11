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

//! The ACPI HPET table module: re-exports the `Hpet` table, its
//! `PageProtection` field, the register bit modules and period limits, and
//! exposes the `registers` submodule.

mod bits;
mod protection;
mod table;

pub mod registers;

pub use bits::{gcap_bits, gconf_bits, int_type, timer_bits};
pub use bits::{FEMTOSECONDS_PER_SECOND, MAX_PERIOD_FS, MIN_PERIOD_FS};
pub use protection::PageProtection;
pub use table::Hpet;
