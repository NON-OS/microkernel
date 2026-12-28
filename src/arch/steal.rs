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

//! The time the host held each CPU from running while it could run, which a
//! late timed wait is weighed against. x86_64 reads the steal record KVM
//! keeps for each CPU (`x86_64/hypervisor/steal.rs`); elsewhere, and under
//! any other hypervisor, there is none.

#[cfg(target_arch = "x86_64")]
pub use super::x86_64::hypervisor::{register_this_cpu, stolen_ns};

/// Nothing to name: no steal record on this architecture.
#[cfg(not(target_arch = "x86_64"))]
pub fn register_this_cpu() -> bool {
    false
}

/// None: no steal record on this architecture.
#[cfg(not(target_arch = "x86_64"))]
pub fn stolen_ns(_cpu: usize) -> Option<u64> {
    None
}
