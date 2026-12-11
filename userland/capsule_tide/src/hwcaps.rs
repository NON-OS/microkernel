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
//! The CPU features the kernel hands Tide in its start header. On aarch64 a
//! program at EL0 cannot read the ID registers, so the kernel puts its own
//! `hwcap=<hex>` and `hwcap2=<hex>` words right after the header magic
//! word (`nonos-start/1`), and Tide declares the classes they show: ArmDot
//! for the dot-product instructions, ArmSme for SME with its int8 outer
//! products. An argv without the header, or whose header has no end word,
//! carries no claim, and Tide keeps NEON. The words are read by
//! `hwcap_words`.

/// Reads the argv of this process and declares the Arm classes its header
/// shows. Only aarch64 asks: elsewhere the engine reads the CPU itself,
/// and Tide makes no MkArgs call it does not need.
#[cfg(target_arch = "aarch64")]
pub fn declare() {
    use crate::hwcap_words::{arm_classes, caps};
    use tide_abi::CpuClass;
    let mut buf = [0u8; nonos_libc::ARGV_BYTES_MAX];
    let n = nonos_libc::mk_args(buf.as_mut_ptr(), buf.len());
    let Ok(n) = usize::try_from(n) else { return };
    let Some(words) = caps(&buf[..n.min(buf.len())]) else { return };
    let (dot, sme) = arm_classes(words);
    if dot {
        tide_engine::kernels::declare(CpuClass::ArmDot);
    }
    if sme {
        tide_engine::kernels::declare(CpuClass::ArmSme);
    }
}

/// Nothing to declare: the engine reads CPUID itself.
#[cfg(not(target_arch = "aarch64"))]
pub fn declare() {}
