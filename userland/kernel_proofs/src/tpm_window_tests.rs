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

//! The TPM's register window is the kernel's alone. When the ACPI region
//! rule's list of the kernel's own hardware leaves it out, the ACPI
//! capsule can be granted an OperationRegion over it or describe a
//! platform device over it, and an MMIO grant path that does not forbid it
//! admits it for any device a capsule claims. A capsule holding those pages runs the kernel's
//! key derivations itself (tpm_enroll_proofs, raw_access_tests.rs). The rule
//! is a pure function of facts the kernel supplies, which acpi_region tests
//! over a model; these tests hold the kernel's own supply of those facts to
//! naming the TPM window, so it stays in both lists.

const PROTECTED: &str = include_str!("../../../src/hardware/broker/acpi/kernel/hardware.rs");
const FORBIDDEN: &str = include_str!("../../../src/hardware/broker/mmio/forbidden_ranges.rs");
const FORBIDDEN_TPM: &str = include_str!("../../../src/hardware/broker/mmio/forbidden_tpm.rs");

#[test]
fn the_acpi_rule_counts_the_tpm_window_among_the_kernels_hardware() {
    let body = &PROTECTED[PROTECTED.find("fn protected(").expect("protected")..];
    let tpm = body.find("crate::arch::tpm_window()").expect("the TPM window is asked for");
    assert!(body[tpm..].starts_with("crate::arch::tpm_window().is_some_and(|(at, len)| hit(at, len))"));
    assert!(body[tpm..].contains("return Some(Hardware::Tpm);"), "and refused as the TPM");
    let msix = body.find("protected_regions()").expect("the last check");
    assert!(tpm < msix, "before the function's last check, so every path reaches it");
}

#[test]
fn the_mmio_grant_path_forbids_the_tpm_window() {
    let gather = &FORBIDDEN[FORBIDDEN.find("fn gather()").expect("gather")..];
    let gather = &gather[..gather.find("\n}").expect("end of gather")];
    assert!(gather.contains("super::forbidden_tpm::push(&mut out);"), "{gather}");
    assert!(FORBIDDEN_TPM.contains("crate::arch::tpm_window()"));
    assert!(FORBIDDEN_TPM.contains("out.push((base, base.saturating_add(len)));"));
}

/// A CRB part's control area and buffers outside the window (AMD's firmware
/// TPM, in reserved memory) are in both lists too, asked of the one function
/// that finds them (src/security/tpm/crb/reach.rs).
#[test]
fn both_lists_keep_a_crb_parts_memory_outside_the_window() {
    let body = &PROTECTED[PROTECTED.find("fn protected(").expect("protected")..];
    let reach = body.find("crate::security::tpm::crb::reach()").expect("the CRB part's memory is asked for");
    assert!(body[reach..].contains("return Some(Hardware::Tpm);"), "and refused as the TPM");
    let msix = body.find("protected_regions()").expect("the last check");
    assert!(reach < msix, "before the function's last check");
    assert!(FORBIDDEN_TPM.contains("out.extend_from_slice(crate::security::tpm::crb::reach());"));
}
