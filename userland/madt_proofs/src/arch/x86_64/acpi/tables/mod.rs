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

//! The table layouts the MADT parser reads, mounted as shipped, and the
//! MADT signature the kernel `tables` module defines beside them.

pub mod fadt;

#[path = "../../../../../../../src/arch/x86_64/acpi/tables/madt/mod.rs"]
pub mod madt;

pub mod sdt;

pub use fadt::*;
pub use madt::*;
pub use sdt::*;
pub mod signature;
pub use signature::SIG_MADT;
