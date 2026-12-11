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
//! The side-channel status the boot log prints says what this kernel does,
//! never what the part could do. Retpoline read true with no retpoline code
//! generation in any build, and the L1D flush read as the CPUID bit with no
//! path that issues it, so a part with neither IBRS nor eIBRS logged
//! Spectre v2 as handled.

const TYPES: &str =
    include_str!("../../../../../src/security/hardening/spectre_mitigations/types.rs");
const STATE: &str =
    include_str!("../../../../../src/security/hardening/spectre_mitigations/state.rs");
const ENABLE: &str =
    include_str!("../../../../../src/security/hardening/spectre_mitigations/enable.rs");
const TARGET: &str = include_str!("../../../../../x86_64-nonos.json");

fn code(src: &str) -> String {
    src.lines().map(|l| l.split("//").next().unwrap_or("")).collect::<Vec<_>>().join("\n")
}

#[test]
fn retpoline_is_reported_off_while_no_build_generates_it() {
    assert!(!TARGET.contains("retpoline"), "retpoline codegen is on: report it");
    assert!(code(TYPES).contains("retpoline_enabled: false,"));
    assert!(code(STATE).contains("retpoline_enabled: false,"));
    assert!(!code(ENABLE).contains("retpoline_enabled"), "enable sets retpoline");
}

#[test]
fn the_l1d_flush_is_never_reported_from_cpuid() {
    let enable = code(ENABLE);
    assert!(!enable.contains("l1d_flush_enabled"), "enable reports an L1D flush");
    assert!(code(TYPES).contains("l1d_flush_enabled: false,"));
    assert!(code(STATE).contains("l1d_flush_enabled: false,"));
}
