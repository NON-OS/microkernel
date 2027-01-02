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

//! Secondary CPUs: the roster, release by PSCI or spin table, the entry each
//! secondary runs, and the roll of which are up and which were left out.

mod ap_entry;
pub(in crate::arch::aarch64) mod checkin_wait;
mod left_out;
mod outside;
pub mod roll;
pub mod roster;
mod roster_fill;
pub mod roster_order;
mod spin_table;
mod start_cpus;
mod start_one;
mod start_record;
pub mod start_step;
mod state;
mod stray;

pub use ap_entry::aarch64_ap_entry;
pub use outside::park_outside_roster;
pub use start_cpus::start_secondary_cpus;
pub use state::{is_left_out, online_cpu_count};
