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
//! Classes a host declares: instructions the CPU has that the engine cannot
//! know for itself, because the OS keeps the facts or must first grant the
//! state. The dot product of Arm sits in a system register user code may not
//! read on every OS; the AMX tiles of Intel are the only once Linux of each process
//! grants them (arch_prctl). The host asks its OS and declares what it got.

use core::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use tide_abi::CpuClass;

static DECLARED: AtomicU32 = AtomicU32::new(0);

fn bit(class: CpuClass) -> u32 {
    1 << (class as u32 % 32)
}

/// Declares that this CPU has `class` instructions and this process may
/// use them. A host declares only what its OS reported or granted; a wrong
/// declaration faults on the first instruction the process may not run.
pub fn declare(class: CpuClass) {
    DECLARED.fetch_or(bit(class), Ordering::Relaxed);
}

// Read by the x86 and Arm class checks; a wasm32 build has none to check.
#[cfg(any(target_arch = "x86_64", target_arch = "aarch64"))]
pub fn declared(class: CpuClass) -> bool {
    DECLARED.load(Ordering::Relaxed) & bit(class) != 0
}

static NARROW: AtomicBool = AtomicBool::new(false);

/// Declares that this CPU runs a 512-bit instruction as two 256-bit halves
/// (AMD Zen 4 among them), so the VNNI kernels may form their sums 256
/// bits at a time. The bits are the same either way; only the speed is not.
pub fn prefer_narrow(on: bool) {
    NARROW.store(on, Ordering::Relaxed);
}

#[cfg(target_arch = "x86_64")]
pub(crate) fn narrow() -> bool {
    NARROW.load(Ordering::Relaxed)
}
