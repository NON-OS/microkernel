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

//! The disk serial is a hint for the order of the pass alone: a disk whose
//! serial is NONOS-PACKAGES and whose header does not verify is refused,
//! and the role goes to a verified header, never to a serial.

use super::rule::{Drives, Offer, PACKAGES};
use super::serial_rule::{asked_order, role_named};

const PASS: &str = include_str!("../../../../src/hardware/block_device/data_drive/pass.rs");
const SERIAL: &str = include_str!("../../../../src/hardware/block_device/data_drive/serial.rs");

/// The pass as pass.rs runs it: asked in `asked_order`, and only a header
/// that verified (`Some(role)`) offered. None stands for a header that is
/// unsigned, signed by another key, below its floor or malformed.
fn kept(instances: &[(&[u8], Option<u8>)]) -> Option<usize> {
    let named: Vec<bool> = instances.iter().map(|(s, _)| role_named(s).is_some()).collect();
    let mut drives: Drives<usize> = Drives::new();
    for i in asked_order(&named) {
        if let Some(role) = instances[i].1 {
            let _: Offer = drives.offer(role, i, 8, None);
        }
    }
    drives.get(PACKAGES).map(|(i, _)| i)
}

#[test]
fn a_packages_serial_with_a_bad_header_is_refused() {
    assert_eq!(kept(&[(b"NONOS-PACKAGES", None)]), None);
    let beside: [(&[u8], Option<u8>); 2] = [(b"NONOS-DATA", None), (b"NONOS-PACKAGES", None)];
    assert_eq!(kept(&beside), None);
    // A verified drive without the serial is kept; the serial gave no role.
    let verified_elsewhere: [(&[u8], Option<u8>); 2] =
        [(b"", Some(PACKAGES)), (b"NONOS-PACKAGES", None)];
    assert_eq!(kept(&verified_elsewhere), Some(0));
}

#[test]
fn the_pass_takes_the_role_from_the_verified_header_alone() {
    let s: String = PASS.split_whitespace().collect();
    let signed = s.find("ifverify::signed_by_anchor(&block)").expect("the signature check");
    let offer = s.find("DRIVES.lock().offer(role,b,").expect("the offer");
    assert!(signed < offer, "a drive is offered before its header verifies");
    assert!(
        s.contains("Ok(_)=>{refused(b,Refused::Signature);continue;}"),
        "a bad signature is kept"
    );
    for name in ["role_named", "serial_rule", "virtio_blk_capsule::serial"] {
        assert!(!PASS.contains(name), "pass.rs reads the serial ({name})");
    }
    // serial.rs turns a serial into an order and nothing else.
    let s: String = SERIAL.split_whitespace().collect();
    assert!(
        s.contains("serial.is_ok_and(|s|role_named(&s).is_some())"),
        "a serial gives more than a bool"
    );
    assert!(
        s.contains("asked_order(&named).map(|i|all[i]).collect()"),
        "by_serial is not an order"
    );
}
