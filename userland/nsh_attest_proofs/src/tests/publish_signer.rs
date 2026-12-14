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

//! The signer of a publish quote must be the qualified name of the
//! publish template holding the carried point, under the owner hierarchy.
//! Each case below is signed by the key the document carries, so the
//! signature verifies and only the name refuses it.

use nonos_hash::sha256;
use nsh_attest::publish::{check_publish, public_area, qualified_name, Publish};
use nsh_attest::Refusal;

use crate::build::ak::Key;
use crate::build::publish::{Pub, PUB_KEY};

/// The qualified name of `area` under `hierarchy`.
fn named(area: &[u8], hierarchy: u32) -> Vec<u8> {
    let mut name = vec![0x00, 0x0B];
    name.extend(sha256(area));
    let mut under = hierarchy.to_be_bytes().to_vec();
    under.extend(&name);
    [&[0x00, 0x0B][..], &sha256(&under)[..]].concat()
}

fn signed_by_name(signer: Vec<u8>) -> Option<Refusal> {
    let mut p = Pub::honest([6; 32], [0xA7; 32]);
    p.quote.signer = signer;
    let b = p.bytes();
    check_publish(&Publish::parse(&b).unwrap()).err()
}

#[test]
fn the_name_of_the_template_under_the_owner_passes() {
    let point = Key::new(PUB_KEY).public();
    assert_eq!(signed_by_name(qualified_name(&point).to_vec()), None);
    assert_eq!(signed_by_name(named(&public_area(&point), 0x4000_0001)), None);
}

#[test]
fn the_name_of_the_machine_key_is_refused() {
    let machine = qualified_name(&Key::new(1).public()).to_vec();
    assert_eq!(signed_by_name(machine), Some(Refusal::Signer));
}

#[test]
fn a_key_with_other_attributes_is_refused() {
    let mut area = public_area(&Key::new(PUB_KEY).public());
    // fixedTPM, fixedParent, sensitiveDataOrigin, userWithAuth, sign, no restricted bit.
    area[4..8].copy_from_slice(&0x0004_0072u32.to_be_bytes());
    assert_eq!(signed_by_name(named(&area, 0x4000_0001)), Some(Refusal::Signer));
}

#[test]
fn a_key_of_another_hierarchy_is_refused() {
    let area = public_area(&Key::new(PUB_KEY).public());
    for hierarchy in [0x4000_0007, 0x4000_000B, 0x4000_000C] {
        assert_eq!(signed_by_name(named(&area, hierarchy)), Some(Refusal::Signer), "{hierarchy:x}");
    }
}
