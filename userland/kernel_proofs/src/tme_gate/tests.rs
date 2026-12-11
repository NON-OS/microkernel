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

use super::error::MemEncryptionError;
use super::sme::init_sme::init_sme;
use super::tme::{enable_tme, init_tme};
use super::types::EncryptionCapability;

#[test]
fn a_part_without_tme_is_refused_before_any_msr() {
    let cap = EncryptionCapability::none();
    assert!(!cap.tme_supported);
    assert!(matches!(init_tme(&cap), Err(MemEncryptionError::NotSupported)));
    assert!(matches!(enable_tme(&cap), Err(MemEncryptionError::NotSupported)));
}

/// A guest without SEV is refused before an MSR read.
#[test]
fn a_guest_without_sev_is_refused_before_any_msr() {
    let mut cap = EncryptionCapability::none();
    cap.sme_supported = true;
    cap.hypervisor = true;
    assert!(matches!(init_sme(&cap), Err(MemEncryptionError::NotSupported)));
}

/// TME is reported as firmware left it; the kernel writes no TME MSR.
#[test]
fn tme_is_never_turned_on_by_the_kernel() {
    let tme = include_str!("../../../../src/memory/encryption/tme.rs");
    let msr = include_str!("../../../../src/memory/encryption/msr.rs");
    assert!(!tme.contains("wrmsr"));
    assert!(!msr.contains("wrmsr"));
}

#[test]
fn tme_refuses_when_privileged_register_reads_are_unavailable() {
    let mut cap = EncryptionCapability::none();
    cap.tme_supported = true;
    assert_eq!(init_tme(&cap), Err(MemEncryptionError::MsrAccessDenied));
    assert_eq!(enable_tme(&cap), Err(MemEncryptionError::MsrAccessDenied));
}

#[test]
fn sme_refuses_when_privileged_register_reads_are_unavailable() {
    let mut cap = EncryptionCapability::none();
    cap.sme_supported = true;
    assert_eq!(init_sme(&cap), Err(MemEncryptionError::MsrAccessDenied));
    cap.hypervisor = true;
    cap.sev_supported = true;
    assert_eq!(init_sme(&cap), Err(MemEncryptionError::MsrAccessDenied));
}
