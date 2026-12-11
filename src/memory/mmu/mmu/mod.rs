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

//! The `MMU` object: core state, init, page and range mapping, page tables,
//! CPU protection setup and reporting, and TLB invalidation.

mod api;
mod core;
mod init;
mod mapping;
mod page_tables;
mod protect;
mod protection;
mod tlb;

pub use api::*;
pub use core::MMU;
pub use protect::report as report_protection;
pub use protect::{
    apply_this_cpu as apply_protection_this_cpu, matches_boot as protection_matches_boot,
    report_cpu as report_protection_cpu,
};
