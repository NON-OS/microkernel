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

//! A machine bundle verifies only as its proof was made: for the nonce in
//! its head, under the pinned boot, kernel and registrar roots, checked on a
//! day the registrar is good; anything else is refused with the check it
//! failed.

use nonos_proof_abi::{encode_machine, verify_machine, Refusal};

use crate::fixture::{machine, machine_device, DAY, MACHINE_NONCE};

#[test]
fn the_honest_bundle_verifies_and_says_its_nonce() {
    let (b, pins) = machine();
    let v = verify_machine(&b, &MACHINE_NONCE, &pins.trust(), DAY).expect("verifies");
    assert_eq!((v.nonce, v.capsules), (MACHINE_NONCE, 0));
    assert_eq!(verify_machine(&b, &[0; 32], &pins.trust(), DAY), Err(Refusal::DeviceBinding));
    let again = verify_machine(&b, &MACHINE_NONCE, &pins.trust(), DAY + 1).expect("verifies");
    assert_eq!(v.tag, again.tag, "one device, one tag per nonce");
}

#[test]
fn the_proof_under_another_nonce_is_unbound() {
    let (device, pins) = machine_device();
    let other = encode_machine(&[0; 32], device).expect("a bundle");
    assert_eq!(verify_machine(&other, &[0; 32], &pins.trust(), DAY), Err(Refusal::DeviceBinding));
}

#[test]
fn roots_and_registrar_life_are_the_verifiers() {
    let (b, pins) = machine();
    let mut p = pins.clone();
    p.boot_root[0] ^= 1;
    assert_eq!(
        verify_machine(&b, &MACHINE_NONCE, &p.trust(), DAY),
        Err(Refusal::DeviceTrust),
        "boot"
    );
    let mut p = pins.clone();
    p.kernel_root[0] ^= 1;
    assert_eq!(
        verify_machine(&b, &MACHINE_NONCE, &p.trust(), DAY),
        Err(Refusal::DeviceTrust),
        "kernel"
    );
    let mut p = pins.clone();
    p.registrars.clear();
    assert_eq!(
        verify_machine(&b, &MACHINE_NONCE, &p.trust(), DAY),
        Err(Refusal::DeviceTrust),
        "registrar"
    );
    let late = verify_machine(&b, &MACHINE_NONCE, &pins.trust(), DAY + 400);
    assert_eq!(late, Err(Refusal::DeviceTrust), "checked past its life");
}

#[test]
fn a_flipped_proof_byte_or_a_torn_bundle_is_refused() {
    let (device, pins) = machine_device();
    let mut d = device.to_vec();
    let n = d.len();
    d[n - 9] ^= 1;
    let flipped = encode_machine(&MACHINE_NONCE, &d).expect("a bundle");
    assert!(verify_machine(&flipped, &MACHINE_NONCE, &pins.trust(), DAY).is_err(), "a proof byte");
    let (b, _) = machine();
    assert_eq!(
        verify_machine(&b[..b.len() - 1], &MACHINE_NONCE, &pins.trust(), DAY),
        Err(Refusal::Format)
    );
}
