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
// The trap of each NONOS target (target_os "none": userland/*-nonos-user.json).
// A host build of the same arch has no NONOS kernel under it, and its own
// kernel takes the instruction for one of its own calls: Linux answers a
// NONOS call number with ENOSYS, macOS kills the process with SIGSYS. So a
// host build, as anything else with no trap of its own, gets the stub, which
// answers every call as refused with ENOSYS, as Linux did, and runs no
// instruction at all.
#[cfg(all(target_os = "none", target_arch = "aarch64"))]
mod aarch64;
#[cfg(not(all(
    target_os = "none",
    any(target_arch = "x86_64", target_arch = "aarch64", target_arch = "riscv64")
)))]
mod fallback;
#[cfg(all(target_os = "none", target_arch = "riscv64"))]
mod riscv64;
#[cfg(all(target_os = "none", target_arch = "x86_64"))]
mod x86;
#[cfg(all(target_os = "none", target_arch = "x86_64"))]
mod x86_asm;

#[cfg(all(target_os = "none", target_arch = "aarch64"))]
pub(super) use aarch64::raw;
#[cfg(all(target_os = "none", target_arch = "aarch64"))]
pub use aarch64::TRAP;
#[cfg(not(all(
    target_os = "none",
    any(target_arch = "x86_64", target_arch = "aarch64", target_arch = "riscv64")
)))]
pub(super) use fallback::raw;
#[cfg(not(all(
    target_os = "none",
    any(target_arch = "x86_64", target_arch = "aarch64", target_arch = "riscv64")
)))]
pub use fallback::TRAP;
#[cfg(all(target_os = "none", target_arch = "riscv64"))]
pub(super) use riscv64::raw;
#[cfg(all(target_os = "none", target_arch = "riscv64"))]
pub use riscv64::TRAP;
#[cfg(all(target_os = "none", target_arch = "x86_64"))]
pub(super) use x86::raw;
#[cfg(all(target_os = "none", target_arch = "x86_64"))]
pub use x86::TRAP;
