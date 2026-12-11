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

use super::rule::{with_baseline, DE, MCE};

const CR4: &str = include_str!("../../../../src/memory/mmu/mmu/protect/cr4.rs");
const CPUID: &str = include_str!("../../../../src/memory/mmu/mmu/protect/cpuid.rs");

/// Starting values: zero, all ones, the reset value with PAE and the
/// trampoline bits, what the test firmware left, and every single bit.
fn starts() -> impl Iterator<Item = u64> {
    [0u64, u64::MAX, 0x0000_0630, 0x0000_0668, 0x0034_06e8]
        .into_iter()
        .chain((0..64).map(|b| 1u64 << b))
}

#[test]
fn de_and_mce_are_set_where_present_and_nothing_else_moves() {
    for cr4 in starts() {
        for (de, mce) in [(false, false), (true, false), (false, true), (true, true)] {
            let out = with_baseline(cr4, de, mce);
            assert_eq!(out & DE != 0, de || cr4 & DE != 0, "{cr4:#x} de {de}");
            assert_eq!(out & MCE != 0, mce || cr4 & MCE != 0, "{cr4:#x} mce {mce}");
            assert_eq!(out & !(DE | MCE), cr4 & !(DE | MCE), "{cr4:#x}: another bit moved");
        }
    }
    assert_eq!(with_baseline(0, true, true), DE | MCE, "an AP from reset gets both");
}

#[test]
fn every_cpu_applies_the_baseline_from_cpuid() {
    let call = "baseline::with_baseline(read(), have.de, have.mce)";
    let applied = CR4.find(call).unwrap_or(usize::MAX);
    let written = CR4.find("    write(cr4);").unwrap_or(usize::MAX);
    assert!(applied < usize::MAX && written < usize::MAX, "the baseline or the write is missing");
    assert!(applied < written, "the baseline must be in the value written");
    assert!(CPUID.contains("de: basic_edx & CPUID_EDX_DE != 0"), "DE from CPUID leaf 1");
    assert!(CPUID.contains("mce: basic_edx & CPUID_EDX_MCE != 0"), "MCE from CPUID leaf 1");
}
