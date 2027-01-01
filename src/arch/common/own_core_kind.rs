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

//! `own_core_kind`: this CPU `CoreKind` on hybrid parts, read through
//! CPUID on x86_64 and from the affinities on Apple cores; `None` on riscv64.

use crate::smp::topology::CoreKind;

/// Whether work nobody waits on is offered to an efficiency core first.
/// x86_64 offers every wake in one order.
pub(crate) const BACKGROUND_ON_EFFICIENCY: bool = cfg!(target_arch = "aarch64");

/// The core kind of this CPU on a part whose cores differ, read on that CPU.
///
/// x86_64: Intel hybrid parts, through CPUID. aarch64: Apple parts, by the
/// affinities the tree lists. riscv64 reports none.
pub(crate) fn own_core_kind() -> Option<CoreKind> {
    #[cfg(target_arch = "x86_64")]
    return crate::arch::x86_64::cpu::own_core_kind();

    #[cfg(target_arch = "aarch64")]
    return crate::arch::aarch64::cpu::own_core_kind();

    #[cfg(not(any(target_arch = "x86_64", target_arch = "aarch64")))]
    return None;
}
