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

//! `firmware_entropy`: the boot seed of the loader condensed to 32 bytes, taken
//! once from `/chosen` `rng-seed` on aarch64 and riscv64; `None` on x86_64.

/// A seed the firmware or loader handed over, condensed to 32 bytes, once.
///
/// aarch64 and riscv64: the device tree `/chosen` `rng-seed`. x86_64 seeds
/// from the handoff of its loader on its own entry path.
pub(crate) fn firmware_entropy() -> Option<[u8; 32]> {
    #[cfg(any(target_arch = "aarch64", target_arch = "riscv64"))]
    return crate::arch::common::boot_entropy::take();

    #[cfg(not(any(target_arch = "aarch64", target_arch = "riscv64")))]
    return None;
}
