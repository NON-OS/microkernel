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

//! `apple_silicon`: whether the machine is an Apple silicon Mac, for code
//! that treats what Apple built into one apart.

/// Whether an Apple interrupt controller runs the machine, which no board but
/// an Apple silicon Mac has. Settled before any driver starts. x86_64 and
/// riscv64: never.
pub(crate) fn apple_silicon() -> bool {
    #[cfg(target_arch = "aarch64")]
    return crate::arch::aarch64::interrupt_controller::is_apple();

    #[cfg(not(target_arch = "aarch64"))]
    return false;
}
