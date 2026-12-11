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
//! What an AArch64 CPU has. NEON is in every AArch64 target the engine is
//! built for. Whether the dot-product extension is there lives in a system
//! register that user code may not read on every OS, so the engine takes it
//! from the build, or from the host, which asks its OS (the hwcaps of Linux, the
//! NONOS kernel CPU record) and declares it.

use core::sync::atomic::{AtomicU32, Ordering};
use tide_abi::CpuClass;

static DECLARED: AtomicU32 = AtomicU32::new(0);

fn bit(class: CpuClass) -> u32 {
    1 << (class as u32 % 32)
}

/// Declares that this CPU has `class` instructions. A host declares
/// only what its OS reported; a wrong declaration faults on the first
/// instruction the CPU lacks.
pub fn declare(class: CpuClass) {
    DECLARED.fetch_or(bit(class), Ordering::Relaxed);
}

pub fn available(class: CpuClass) -> bool {
    match class {
        CpuClass::ArmNeon => cfg!(target_feature = "neon"),
        CpuClass::ArmDot => {
            cfg!(target_feature = "neon")
                && (cfg!(target_feature = "dotprod")
                    || DECLARED.load(Ordering::Relaxed) & bit(class) != 0)
        }
        _ => false,
    }
}
