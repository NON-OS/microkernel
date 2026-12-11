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

//! Shared pieces of the hostile guests.

pub mod arg;
#[cfg(target_arch = "aarch64")]
mod arm64_call;
#[cfg(target_arch = "aarch64")]
mod arm64_nr;
pub mod attack_line;
pub mod child_wait;
pub mod bounds_probe;
pub mod clock_probe;
pub mod signal_probe;
pub mod dyn_probe;
pub mod exec_child;
pub mod exec_probe;
pub mod fs_links;
pub mod fs_paths;
pub mod fp_probe;
pub mod fs_probe;
pub mod life_probe;
pub mod native_probe;
pub mod proc_probe;
pub mod report;
pub mod sep_child;
pub mod sep_probe;
pub mod shared_name;
pub mod state_probe;
#[cfg(target_arch = "x86_64")]
pub mod state_regs;
#[cfg(target_arch = "aarch64")]
pub mod state_regs_arm64;
#[cfg(target_arch = "x86_64")]
pub mod state_regs_sse;
pub mod sys;
pub mod vm_probe;
pub mod wl;
