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

//! Enrol in the table: MkEnroll admits DeviceSecret or Enrol, and Enrol
//! opens no other device-proof call, neither the device secret nor the boot
//! slots. The operation it may not make, AkSign, is refused in the handler
//! (`request::permitted`, proved in tpm_enroll_proofs).

use super::cap_table::is_allowed;
use crate::capabilities::{Capability, CapabilityToken};
use crate::syscall::numbers::SyscallNumber as N;

fn holding(caps: &[Capability]) -> CapabilityToken {
    CapabilityToken::with_caps(caps)
}

#[test]
fn mk_enroll_admits_device_secret_or_enrol() {
    assert!(is_allowed(&holding(&[Capability::DeviceSecret]), N::MkEnroll, true));
    assert!(is_allowed(&holding(&[Capability::Enrol]), N::MkEnroll, true));
    let others = [Capability::AttestRead, Capability::Crypto, Capability::EnrolDevRoot];
    assert!(!is_allowed(&holding(&others), N::MkEnroll, true));
    assert!(!is_allowed(&holding(&[]), N::MkEnroll, true));
}

#[test]
fn enrol_opens_neither_the_device_secret_nor_the_boot_slots() {
    let enrol = holding(&[Capability::Enrol]);
    assert!(!is_allowed(&enrol, N::MkDeviceSecret, true));
    assert!(!is_allowed(&enrol, N::MkBootSlots, true));
    assert!(is_allowed(&holding(&[Capability::DeviceSecret]), N::MkDeviceSecret, true));
}

#[test]
fn enrol_is_its_own_bit_and_never_ambient() {
    assert_eq!(Capability::Enrol.bit(), 1 << 51);
    let ambient = include_str!("../../../../../src/process/core/table/ambient.rs");
    let forbidden = ambient.split("FORBIDDEN_AMBIENT").nth(1).unwrap_or("");
    assert!(forbidden.contains("Capability::Enrol.bit()"), "Enrol must never be ambient");
}
