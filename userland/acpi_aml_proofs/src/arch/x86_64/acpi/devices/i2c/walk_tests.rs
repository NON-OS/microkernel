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

//! The device walk pinned on hand-built AML: names, parents and the offsets
//! of the body of each Device, before and after the body became offsets.

use super::walk::devices;

/// `op`, a one-byte PkgLength, a NameSeg, then `body`.
fn pkg(op: &[u8], name: &[u8; 4], body: &[u8]) -> Vec<u8> {
    let len = 1 + 4 + body.len();
    assert!(len < 64);
    let mut v = op.to_vec();
    v.push(len as u8);
    v.extend_from_slice(name);
    v.extend_from_slice(body);
    v
}

const SCOPE: &[u8] = &[0x10];
const DEVICE: &[u8] = &[0x5B, 0x82];
const ADR: &[u8] = b"\x08_ADR\x0a\x05";
const STA: &[u8] = b"\x08_STA\x0a\x0f";

#[test]
fn nested_device_bodies_stop_at_the_first_nested_device() {
    let tpd = pkg(DEVICE, b"TPD0", STA);
    let i2c = pkg(DEVICE, b"I2C1", &[ADR, &tpd].concat());
    let aml = pkg(SCOPE, b"_SB_", &i2c);
    let found = devices(&aml);
    assert_eq!(found.len(), 2);
    assert_eq!((found[0].name, found[0].parent), (*b"I2C1", *b"_SB_"));
    assert_eq!(found[0].body(&aml), ADR);
    assert_eq!((found[0].body_start, found[0].body_end), (13, 13 + ADR.len()));
    assert_eq!((found[1].name, found[1].parent), (*b"TPD0", *b"I2C1"));
    assert_eq!(found[1].body(&aml), STA);
    assert_eq!(found[1].body_end, aml.len());
}

#[test]
fn a_device_at_the_root_has_no_parent_and_its_whole_body() {
    let aml = pkg(DEVICE, b"DEV0", &[STA, ADR].concat());
    let found = devices(&aml);
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].parent, [0; 4]);
    assert_eq!(found[0].body(&aml), [STA, ADR].concat());
}

#[test]
fn a_package_longer_than_its_enclosing_scope_is_not_a_device() {
    let mut aml = pkg(SCOPE, b"_SB_", &pkg(DEVICE, b"DEV0", STA));
    // The PkgLength of the Device now runs past the end of the Scope.
    aml[7] += 4;
    assert!(devices(&aml).is_empty());
}

#[test]
fn a_bad_name_or_short_input_finds_nothing() {
    assert!(devices(&[]).is_empty());
    assert!(devices(&[0x5B]).is_empty());
    assert!(devices(&pkg(DEVICE, b"d!v0", STA)).is_empty());
}
