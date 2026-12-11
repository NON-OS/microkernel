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

//! The ACPI FADT table module: declares the `Fadt` layout, address, boot
//! and method parts, and re-exports `Fadt`, `PmProfile`, the boot and FADT
//! flag sets and the PM1 register bit modules.

mod fadt;
mod fadt_addresses;
mod fadt_boot;
mod fadt_methods;
mod fadt_struct;
mod flags;
mod pm_registers;
mod profile;

pub use fadt::Fadt;
pub use flags::{boot_flags, fadt_flags};
pub use pm_registers::{pm1_control, pm1_enable, pm1_status};
pub use profile::PmProfile;
