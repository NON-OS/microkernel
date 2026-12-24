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

//! The boot DMA pass over the loader's DMA record, and the functions it kept
//! out of every domain. x86_64 runs it (`x86_64/dma_pass`). aarch64 and
//! riscv64 boot from a device tree with no such record: the pass does
//! nothing there and keeps nothing out.

#[cfg(target_arch = "x86_64")]
pub use super::x86_64::dma_pass::kept::{any_blocked, blocked};
#[cfg(target_arch = "x86_64")]
pub use super::x86_64::dma_pass::run_boot_pass;

/// No DMA record to act on.
#[cfg(not(target_arch = "x86_64"))]
pub fn run_boot_pass() {}

/// Nothing was kept out.
#[cfg(not(target_arch = "x86_64"))]
pub fn any_blocked() -> bool {
    false
}

/// No function was kept out.
#[cfg(not(target_arch = "x86_64"))]
pub fn blocked(_key: (u16, u8, u8)) -> bool {
    false
}
