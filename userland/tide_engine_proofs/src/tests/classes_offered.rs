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
//! The classes each architecture offers: the AArch64 tables on an AArch64
//! CPU, and on x86-64 the widest class the CPU and its OS run.

use tide_engine::CpuClass;

#[test]
#[cfg(target_arch = "aarch64")]
fn aarch64_tables_are_offered() {
    let dot = std::arch::is_aarch64_feature_detected!("dotprod");
    assert!(crate::cpu::table(CpuClass::ArmNeon).is_some());
    assert_eq!(crate::cpu::table(CpuClass::ArmDot).is_some(), dot);
    let want = if dot { CpuClass::ArmDot } else { CpuClass::ArmNeon };
    assert_eq!(tide_engine::kernels::best().class, want);
}

/// The class engine.tide runs is the widest this CPU and its OS offer:
/// AMX where granted, then VNNI, then AVX-512, then AVX2. A guest with the
/// AVX-512 state on (XCR0 bits 5 to 7) ran AVX2 while AVX2 was preferred.
#[test]
#[cfg(target_arch = "x86_64")]
fn x86_runs_its_widest_class() {
    let offered = |c| crate::cpu::table(c).is_some();
    let want = [CpuClass::X86Amx, CpuClass::X86Vnni, CpuClass::X86Avx512, CpuClass::X86V3]
        .into_iter()
        .find(|c| offered(*c))
        .unwrap_or(CpuClass::Scalar);
    assert_eq!(tide_engine::kernels::best().class, want);
}
