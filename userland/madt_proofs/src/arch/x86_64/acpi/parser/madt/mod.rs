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

//! The MADT parser, every file mounted as shipped.

#[path = "../../../../../../../../src/arch/x86_64/acpi/parser/madt/entries.rs"]
pub mod entries;

#[path = "../../../../../../../../src/arch/x86_64/acpi/parser/madt/record.rs"]
pub mod record;

pub use entries::*;
#[path = "../../../../../../../../src/arch/x86_64/acpi/parser/madt/parse.rs"]
pub mod parse;
#[path = "../../../../../../../../src/arch/x86_64/acpi/parser/madt/walk.rs"]
pub mod walk;
#[path = "../../../../../../../../src/arch/x86_64/acpi/parser/madt/x2apic.rs"]
pub mod x2apic;
