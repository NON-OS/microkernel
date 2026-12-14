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

//! Rows e and f of step 7 on the publish path: the quote binds this head
//! and this developer key, selects PCR 8 and 9 alone, is signed by the key
//! the document carries, and that key is by its qualified name a publish
//! key of the owner hierarchy.

use nonos_hash::sha256;
use nsh_attest::publish::{check_publish, qualified_name, qualifying, Publish};
use nsh_attest::quote::{bitmap, pcr_digest};
use nsh_attest::Refusal;

use crate::build::ak::Key;
use crate::build::publish::{Pub, PUB_KEY};

fn checked(p: &Pub) -> Result<(), Refusal> {
    let b = p.bytes();
    let doc = Publish::parse(&b)?;
    check_publish(&doc).map(|_| ())
}

fn honest() -> Pub {
    Pub::honest([6; 32], [0xA7; 32])
}

#[test]
fn an_honest_document_passes() {
    assert_eq!(checked(&honest()), Ok(()));
}

#[test]
fn the_binding_moves_with_each_input_and_the_context() {
    let q = qualifying(&[6; 32], &[0xA7; 32]);
    assert_ne!(q, qualifying(&[7; 32], &[0xA7; 32]));
    assert_ne!(q, qualifying(&[6; 32], &[0xA8; 32]));
    let mut machine = blake3::Hasher::new();
    machine.update(b"nonos.attest.bind.v4");
    machine.update(&[6; 32]);
    machine.update(&[0xA7; 32]);
    assert_ne!(&q, machine.finalize().as_bytes());
}

#[test]
fn another_head_or_developer_key_is_binding() {
    let mut h = honest();
    h.head = [7; 32];
    assert_eq!(checked(&h), Err(Refusal::Binding));
    let mut k = honest();
    k.app_key = [0xA8; 32];
    assert_eq!(checked(&k), Err(Refusal::Binding));
}

#[test]
fn another_selection_or_value_is_refused() {
    let mut s = honest();
    s.quote.selections = vec![(0x000B, bitmap(&[8, 9, 14]).to_vec())];
    assert_eq!(checked(&s), Err(Refusal::Selection));
    let mut v = honest();
    v.pcr8 = [0x88; 32];
    assert_eq!(checked(&v), Err(Refusal::PcrDigest));
    let mut d = honest();
    d.quote.digest = pcr_digest(&[&[8; 32]]).to_vec();
    assert_eq!(checked(&d), Err(Refusal::PcrDigest));
}

#[test]
fn a_signature_by_another_key_is_refused() {
    let mut p = honest();
    p.signs = PUB_KEY + 1;
    assert_eq!(checked(&p), Err(Refusal::Signature));
}

#[test]
fn a_signer_that_is_not_the_publish_key_of_the_owner_is_refused() {
    let point = Key::new(PUB_KEY).public();
    let endorsement = {
        let mut name = vec![0x00, 0x0B];
        name.extend(sha256(&nsh_attest::publish::public_area(&point)));
        let mut under = 0x4000_000Bu32.to_be_bytes().to_vec();
        under.extend(&name);
        [&[0x00, 0x0B][..], &sha256(&under)[..]].concat()
    };
    let other_point = qualified_name(&Key::new(PUB_KEY + 1).public()).to_vec();
    for signer in [endorsement, other_point] {
        let mut p = honest();
        p.quote.signer = signer;
        assert_eq!(checked(&p), Err(Refusal::Signer));
    }
}
