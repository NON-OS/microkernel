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
//! The tables this CPU runs. The host asks Linux what the engine cannot
//! read for itself, and declares it, as a NONOS host declares what the
//! the CPU record of kernel shows: on AArch64 whether the CPU has the
//! dot-product extension and SME, on x86-64 whether this process has AMX
//! tiles.

use tide_engine::kernels::{self, Kernels};
use tide_engine::CpuClass;

pub fn table(class: CpuClass) -> Option<&'static Kernels> {
    #[cfg(target_arch = "aarch64")]
    if std::arch::is_aarch64_feature_detected!("dotprod") {
        kernels::declare(CpuClass::ArmDot);
    }
    #[cfg(target_arch = "aarch64")]
    grant_sme();
    #[cfg(target_arch = "x86_64")]
    grant_amx();
    kernels::kernels(class)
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

/// Declares SME when the hwcaps of Linux (AT_HWCAP2, read from the process
/// auxiliary vector) report the unit and its int8 outer products.
#[cfg(all(target_arch = "aarch64", not(target_os = "macos")))]
fn grant_sme() {
    const AT_HWCAP2: u64 = 26;
    const SME: u64 = 1 << 23;
    const SME_I8I32: u64 = 1 << 26;
    let Ok(auxv) = std::fs::read("/proc/self/auxv") else { return };
    let caps = auxv.chunks_exact(16).find_map(|e| {
        let (key, value) = e.split_at(8);
        let key = u64::from_le_bytes(key.try_into().ok()?);
        (key == AT_HWCAP2).then(|| value.try_into().ok().map(u64::from_le_bytes))?
    });
    if caps.is_some_and(|c| c & (SME | SME_I8I32) == SME | SME_I8I32) {
        kernels::declare(CpuClass::ArmSme);
    }
}

/// Declares SME when macOS reports the unit and its int8 outer products
/// (the hw.optional.arm sysctls), as on the M4 and M5: macOS has no
/// auxiliary vector to read.
#[cfg(all(target_arch = "aarch64", target_os = "macos"))]
fn grant_sme() {
    const SME: [&str; 2] = ["hw.optional.arm.FEAT_SME\0", "hw.optional.arm.SME_I8I32\0"];
    if SME.iter().all(|n| sysctl_one(n)) {
        kernels::declare(CpuClass::ArmSme);
    }
}

/// Whether the integer sysctl `name` (NUL-terminated) reads 1.
#[cfg(all(target_arch = "aarch64", target_os = "macos"))]
fn sysctl_one(name: &str) -> bool {
    extern "C" {
        fn sysctlbyname(
            name: *const core::ffi::c_char,
            old: *mut core::ffi::c_void,
            old_len: *mut usize,
            new: *mut core::ffi::c_void,
            new_len: usize,
        ) -> i32;
    }
    let (mut value, mut len) = (0i32, core::mem::size_of::<i32>());
    // SAFETY: `name` is NUL-terminated, `value` is `len` writable bytes and
    // `len` says so; nothing is written to the system (new is null).
    let r = unsafe {
        sysctlbyname(
            name.as_ptr().cast(),
            (&mut value as *mut i32).cast(),
            &mut len,
            core::ptr::null_mut(),
            0,
        )
    };
    r == 0 && len == core::mem::size_of::<i32>() && value == 1
}
