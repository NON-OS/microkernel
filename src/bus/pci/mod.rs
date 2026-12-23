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

//! The PCI bus: config access, device scan and lookup, BAR assignment,
//! the device table and, on x86_64, AER reporting.

#[cfg(target_arch = "x86_64")]
mod aer;
mod assign;
mod config;
mod device;
mod find;
mod init;
mod listed;
mod types;

#[cfg(target_arch = "x86_64")]
pub use aer::report_aer;
pub(crate) use assign::boot_command::boot_command;
pub use assign::{assign_unassigned, set_windows};
pub use config::*;
pub use find::*;
pub use init::*;
pub use listed::listed_through;
pub use types::*;
