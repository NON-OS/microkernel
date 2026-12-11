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

//! Kernel core init: the boot entry, the boot framebuffer, platform
//! baseline, secondary CPU start and, on x86-64, boot memory setup.

mod entry;
pub(crate) mod framebuffer;
mod platform;
mod start_secondary;

#[cfg(target_arch = "x86_64")]
pub(crate) mod memory;

pub use entry::{microkernel_init, microkernel_main};
pub use platform::init_platform_baseline;
