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

//! Application processor startup: trampoline entry, bring-up, going live,
//! online publication, idle loop, parking, TSC adjust and user-mode setup,
//! exporting `ap_entry`.

mod bring_up;
mod bring_up_late;
mod entry;
mod go_live;
mod guard_check;
mod idle;
mod idle_steps;
mod online;
mod park;
#[cfg(any(feature = "nonos-smp-park-proof", feature = "nonos-smp-stuck-proof"))]
mod park_proof;
mod tsc_adjust;
mod tsc_adjust_report;
mod user_setup;

pub use entry::ap_entry;
pub(crate) use tsc_adjust::record_boot_cpu as record_boot_tsc_adjust;
