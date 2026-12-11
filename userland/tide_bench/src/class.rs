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
//! CPU classes by the names the bench programs take.

use tide_engine::kernels::{self, Kernels};
use tide_engine::CpuClass;

const NAMES: [(&str, CpuClass); 7] = [
    ("scalar", CpuClass::Scalar),
    ("avx2", CpuClass::X86V3),
    ("avx512", CpuClass::X86Avx512),
    ("vnni", CpuClass::X86Vnni),
    ("amx", CpuClass::X86Amx),
    ("neon", CpuClass::ArmNeon),
    ("dot", CpuClass::ArmDot),
];

pub fn class_named(name: &str) -> Option<CpuClass> {
    NAMES.iter().find(|(n, _)| *n == name).map(|(_, c)| *c)
}

/// Tells the engine what Linux says the CPU has that the engine cannot
/// read for itself.
fn declare() {
    #[cfg(target_arch = "x86_64")]
    grant_amx();
    #[cfg(target_arch = "aarch64")]
    if std::arch::is_aarch64_feature_detected!("dotprod") {
        kernels::declare(CpuClass::ArmDot);
    }
}

pub fn table(class: CpuClass) -> Option<&'static Kernels> {
    declare();
    kernels::kernels(class)
}

pub fn best() -> &'static Kernels {
    declare();
    kernels::best()
}

/// Asks Linux for the tile data state (ARCH_REQ_XCOMP_PERM for
/// XFEATURE_XTILEDATA) and declares AMX when granted. A CPU without the
/// unit refuses, and the class stays unavailable.
#[cfg(target_arch = "x86_64")]
fn grant_amx() {
    use std::sync::Once;
    static ASKED: Once = Once::new();
    ASKED.call_once(|| {
        const ARCH_PRCTL: i64 = 158;
        const ARCH_REQ_XCOMP_PERM: i64 = 0x1023;
        const XFEATURE_XTILEDATA: i64 = 18;
        let r: i64;
        // SAFETY: arch_prctl with this request reads no memory; the
        // syscall clobbers only rcx and r11, both declared.
        unsafe {
            std::arch::asm!("syscall", inlateout("rax") ARCH_PRCTL => r,
                in("rdi") ARCH_REQ_XCOMP_PERM, in("rsi") XFEATURE_XTILEDATA,
                lateout("rcx") _, lateout("r11") _, options(nostack));
        }
        if r == 0 {
            kernels::declare(CpuClass::X86Amx);
        }
    });
}
