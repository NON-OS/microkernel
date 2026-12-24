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

//! The kernel's `src/usercopy` as it ships, over `model`: page tables and
//! frames that are host pages, the x86_64 descriptor of the kernel tree, and
//! a shootdown serve point a test can turn into another CPU's unmap.

extern crate alloc;

pub mod arch;
pub mod check;
pub mod memory;
pub mod model;
pub mod smp;
pub mod syscall;

#[path = "../../../src/usercopy/mod.rs"]
pub mod usercopy;

#[cfg(test)]
mod tests;
